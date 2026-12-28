//! Installed campaign pickups. Stage the view, then leave targeting and
//! inventory changes to the game. Map traversal and crowd AI are separate.
use super::super::{
    actors::{LiveActors, Origin},
    goblinwatch::take_open_item,
};
use super::*;
use crate::mm6::game::{
    actors::{Actor, combat::ActorDead},
    events::chest,
    map::indoor::{BlvDoors, monster_params},
    save::expedition,
    spawn::{SpawnCtx, actor::spawn_actor},
};

use bevy::ecs::system::RunSystemOnce;
use openmm_data::{assets::Actors, blv::Blv, dlv::Dlv};

fn unload(w: &mut World) {
    expedition::unload(w);
    w.remove_resource::<BlvDoors>();
    w.remove_resource::<crate::mm6::game::map::CurrentMap>();
}

/// Spawn the installed DLV actors before and after the checkpoint, retaining
/// their original indices so the death and corpse-removal records match.
fn spawn_carriers(w: &mut World, roster: &Actors) -> Vec<Entity> {
    let mut queue = bevy::ecs::world::CommandQueue::default();
    let mut commands = Commands::new(&mut queue, w);
    let mut ctx = SpawnCtx {
        actors: w
            .resource::<ActiveSave>()
            .actors_on(&w.resource::<WorldState>().map.name),
        game_assets: w.resource(),
        images: &mut default(),
        meshes: &mut default(),
        sprite_materials: &mut default(),
        sprite_cache: &mut default(),
        billboard_shadows: false,
        actor_shadows: false,
    };
    let bodies = roster
        .get_actors()
        .iter()
        .filter_map(|actor| {
            let params = monster_params(actor, Origin::Placed(actor.source_index));
            spawn_actor(&mut commands, &mut ctx, &params, None)
        })
        .collect();
    queue.apply(w);
    bodies
}

/// Fight the carriers, reload the unsearched corpses, then search them
/// through the same inventory and map-removal path as world clicks.
pub(super) fn recover_loot(app: &mut App, carriers: &[(usize, u16)]) {
    let w = app.world_mut();
    let game = w.resource::<GameAssets>();
    let map = w.resource::<WorldState>().map.name.filename();
    let blv = Blv::load(game.assets(), &map).unwrap();
    let dlv = Dlv::new(game.assets(), &map, blv.door_count, blv.doors_data_size).unwrap();
    assert_eq!(dlv.actors.len(), carriers.len());
    for &(slot, item) in carriers {
        assert_eq!(dlv.actors[slot].carried_item, item);
        assert_eq!(w.resource::<WorldState>().game_vars.item_count(item.into()), 0);
    }
    let roster = Actors::from_raw_actors(game.assets(), &map, &dlv.actors, None, game.data()).unwrap();
    let targets = spawn_carriers(w, &roster);
    assert_eq!(targets.len(), carriers.len());
    let member = w.resource::<Party>().active;
    battle::fight_carriers(app, &targets);
    let w = app.world_mut();
    w.resource_mut::<Party>().active = member;
    w.run_system_once(
        |mut save: ResMut<ActiveSave>, world: Res<WorldState>, actors: LiveActors| {
            save.session.actors.record(&world.map.name, &actors);
        },
    )
    .unwrap();
    for target in targets {
        w.despawn(target);
    }
    reload(app);
    let w = app.world_mut();
    let bodies = spawn_carriers(w, &roster);
    assert_eq!(bodies.len(), carriers.len());
    expedition::prepare(w);
    battle::sync_positions(w);
    for (&body, &(slot, item)) in bodies.iter().zip(carriers) {
        assert!(w.get::<Origin>(body) == Some(&Origin::Placed(slot)));
        assert!(w.get::<ActorDead>(body).is_some());
        // The headless app has no renderer to supply mesh visibility.
        w.entity_mut(body).insert(Visibility::Inherited);
        let at = w.get::<Transform>(body).unwrap().translation;
        let feet = at - Vec3::Y * w.get::<Actor>(body).unwrap().sprite_half_height;
        let pose =
            expedition::nearby_view(w, feet, None).unwrap_or_else(|| panic!("{map} slot {slot}: no view of corpse"));
        let count = |w: &World| w.resource::<WorldState>().game_vars.item_count(item.into());
        let far = Transform::from_translation(pose.translation - *pose.forward() * 700.).looking_at(feet, Vec3::Y);
        expedition::interact(w, far, KeyCode::Space);
        assert_eq!(count(w), 0, "{map} slot {slot} out of reach");
        expedition::interact(w, pose, KeyCode::Space);
        assert_eq!(count(w), 1, "{map} slot {slot} item {item}");
        assert!(w.get::<Actor>(body).is_none());
    }
    unload(w);
    reload(app);
    assert!(spawn_carriers(app.world_mut(), &roster).is_empty());
    for &(_, item) in carriers {
        assert_eq!(
            app.world().resource::<WorldState>().game_vars.item_count(item.into()),
            1
        );
    }
}

/// Aim at a visible face of the installed chest, then select the expected
/// cell through the chest handler. Some traps require a second activation.
pub(super) fn search_chest(w: &mut World, event: u16, chest_id: u8, item: u16) {
    use crate::mm6::game::interaction::clickable::Faces;
    expedition::prepare(w);
    let faces = w
        .resource::<Faces>()
        .faces
        .iter()
        .filter(|face| face.event_id == event)
        .map(|face| face.center())
        .collect::<Vec<_>>();
    let map = w.resource::<ActiveSave>().map_name.filename();
    let pose = faces
        .iter()
        .find_map(|&center| expedition::nearby_view(w, center, Some(event)))
        .unwrap_or_else(|| panic!("{map} event {event}: no clear view of {} faces", faces.len()));
    w.remove_resource::<chest::Open>();
    for _ in 0..2 {
        w.resource_mut::<UiState>().mode = UiMode::World;
        expedition::interact(w, pose, KeyCode::KeyE);
        w.run_system_once(process_events).unwrap();
        if w.contains_resource::<chest::Open>() {
            break;
        }
    }
    assert!(
        w.contains_resource::<chest::Open>(),
        "{map} event {event} chest {chest_id}"
    );
    take_open_item(w, chest_id, item);
    unload(w);
}

/// Stage the view beside the installed crystal. The party must hit the
/// actual decoration through indoor geometry before the event can run.
pub(super) fn search_crystal(app: &mut App, event: u16, item: i32) {
    use crate::mm6::{
        game::{map::coords::mm6_position_to_bevy, spawn::decoration::spawn_decoration},
        prepare::loading::PreparedIndoorWorld,
    };
    let w = app.world_mut();
    expedition::prepare(w);
    let mut queue = bevy::ecs::world::CommandQueue::default();
    let mut ctx = SpawnCtx {
        actors: None,
        game_assets: w.resource(),
        images: &mut default(),
        meshes: &mut default(),
        sprite_materials: &mut default(),
        sprite_cache: &mut default(),
        billboard_shadows: false,
        actor_shadows: false,
    };
    let entry = w
        .resource::<PreparedIndoorWorld>()
        .decorations
        .iter()
        .find(|d| d.event_id == event as i16)
        .expect("missing crystal decoration");
    let [x, y, z] = entry.position;
    let crystal = spawn_decoration(
        &mut Commands::new(&mut queue, w),
        &mut ctx,
        entry,
        mm6_position_to_bevy(x, y, z).into(),
        None,
        &mut default(),
    )
    .expect("missing crystal sprite");
    queue.apply(w);
    let at = w.get::<Transform>(crystal).unwrap().translation;
    w.entity_mut(crystal)
        .insert((Visibility::Inherited, GlobalTransform::from_translation(at)));
    w.resource_mut::<UiState>().mode = UiMode::World;
    let count = |w: &World| w.resource::<WorldState>().game_vars.item_count(item);
    assert_eq!(count(w), 0);
    let pose = expedition::nearby_view(w, at, None).expect("no nearby floor in sight of crystal");
    expedition::interact(w, pose, KeyCode::Space);
    app.update();
    let w = app.world_mut();
    assert_eq!(count(w), 1, "crystal {item} before reload");
    w.despawn(crystal);
    unload(w);
}
