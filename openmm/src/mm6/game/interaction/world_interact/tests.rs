use super::*;
use crate::mm6::game::player::party::Party;

#[test]
#[ignore = "uses installed MM6 item data"]
fn space_searches_below_crosshair_once_without_enter_or_click_side_effects() {
    use crate::mm6::game::{actors::projectile::DropItem, events::casting::learned_spell, state::WorldState};
    let mut app = learned_spell(12, 301, 2, 20);
    app.init_resource::<WorldState>()
        .init_resource::<EntitySpatialIndex>()
        .init_resource::<EventQueue>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .add_systems(Update, world_interact_system);
    use bevy::camera::CameraProjection;
    let mut camera = Camera::default();
    camera.computed.clip_from_view = PerspectiveProjection { fov: 1.5, ..default() }.get_clip_from_view();
    app.world_mut().spawn((PlayerCamera, camera, GlobalTransform::IDENTITY));
    let mut ring = [0u8; 28];
    ring[0] = 120;
    ring[4] = 1;
    ring[8] = 3;
    let mut drop_at = |x, y, z| {
        app.world_mut()
            .spawn((
                DropItem {
                    slot: None,
                    item: openmm_data::save::inventory::rewards::LootItem::Generated(ring),
                    radius: 8.,
                },
                GlobalTransform::from_translation(Vec3::new(x, y, z)),
            ))
            .id()
    };
    let hidden = drop_at(0., 40., -100.);
    let side = drop_at(60., 0., -100.);
    let near = drop_at(0., -60., -150.);
    let far = drop_at(0., -60., -240.);
    let distant = drop_at(0., 0., -600.);
    // The upper half is occluded. A center-only wall test would miss this.
    app.insert_resource(OccluderFaces::new(vec![
        crate::mm6::game::map::indoor::OccluderFaceInfo {
            normal: Vec3::Z,
            plane_dist: -50.,
            vertices: vec![
                Vec3::new(-40., 5., -50.),
                Vec3::new(40., 5., -50.),
                Vec3::new(40., 60., -50.),
                Vec3::new(-40., 60., -50.),
            ],
        },
    ]));
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Enter);
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    app.update();
    assert!(app.world().get::<DropItem>(near).is_some());
    app.world_mut().resource_mut::<ButtonInput<MouseButton>>().reset_all();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.reset_all();
    keys.press(KeyCode::Space);
    app.update();
    assert!(app.world().get::<DropItem>(near).is_none());
    let found = app
        .world()
        .resource::<crate::mm6::game::save::ActiveSave>()
        .party
        .characters[0]
        .inspect_item(openmm_data::save::inventory::equipment::Location::Pack(0))
        .unwrap();
    assert_eq!(found.id, 120);
    assert!(!found.identified());
    assert!(
        found
            .enchantment(app.world().resource::<crate::mm6::assets::GameAssets>().assets())
            .unwrap()
            .starts_with("+3 ")
    );
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
    app.update();
    assert!(app.world().get::<DropItem>(far).is_some());
    let mut pad = Gamepad::default();
    pad.digital_mut().press(GamepadButton::West);
    app.world_mut().spawn(pad);
    app.update();
    assert!(app.world().get::<DropItem>(far).is_none());
    for entity in [hidden, side, distant] {
        assert!(app.world().get::<DropItem>(entity).is_some());
    }
}

#[test]
#[ignore = "uses the installed MM6 inventory and monster tables"]
fn space_searches_opaque_corpse_pixels_once() {
    check_body_search(None, "Goblin", 1);
}

#[test]
#[ignore = "uses the installed MM6 inventory and monster tables"]
fn gamepad_searches_opaque_corpse_pixels_once() {
    check_body_search(Some(GamepadButton::West), "Goblin", 1);
}

#[test]
#[ignore = "uses the installed MM6 inventory and monster tables"]
fn space_searches_ironfist_baa_without_dialogue_once() {
    for variant in 1..=3 {
        check_body_search(None, "PeasantM3", variant);
    }
}

fn check_body_search(button: Option<GamepadButton>, family: &str, variant: u8) {
    use crate::mm6::game::{
        actors::{Actor, combat::ActorDead},
        events::casting::learned_spell,
        map::spatial_index::rebuild_and_cull,
        save::actors::Origin,
        spawn::{
            SpawnCtx,
            actor::{ActorKind, ActorSpawnParams, spawn_actor},
        },
        state::WorldState,
    };
    use bevy::camera::CameraProjection;
    let mut app = learned_spell(12, 301, 2, 20);
    app.init_resource::<WorldState>()
        .init_resource::<EntitySpatialIndex>()
        .init_resource::<EventQueue>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .add_systems(Update, (rebuild_and_cull, world_interact_system).chain());
    let mut camera = Camera::default();
    camera.computed.clip_from_view = PerspectiveProjection { fov: 1.5, ..default() }.get_clip_from_view();
    app.world_mut().spawn((PlayerCamera, camera, GlobalTransform::IDENTITY));
    let assets = app.world().resource::<crate::mm6::assets::GameAssets>().clone();
    let stats = assets.data().monsters.get(family, variant).unwrap();
    // Stage a dead placed actor with no dialogue ID using the installed sprite and combat data.
    let mut raw = openmm_data::assets::ddm::Ddm::parse_actors_at(&[0; 548], 0, 1).remove(0);
    raw.monlist_id = (stats.id - 1) as u8;
    raw.name = stats.display_name.clone();
    raw.ai_state = openmm_data::assets::AIState::Dead as u16;
    let roster =
        openmm_data::assets::Actors::from_raw_actors(assets.assets(), "outd3.odm", &[raw], None, assets.data())
            .unwrap();
    let entry = &roster.get_actors()[0];
    assert_eq!(entry.is_npc(), family == "PeasantM3");
    let mut ctx = SpawnCtx {
        actors: None,
        game_assets: &assets,
        images: &mut default(),
        meshes: &mut default(),
        sprite_materials: &mut default(),
        sprite_cache: &mut default(),
        billboard_shadows: false,
        actor_shadows: false,
    };
    let params = ActorSpawnParams {
        kind: if entry.is_npc() {
            ActorKind::Npc {
                hover_name: entry.name.split_whitespace().next().unwrap(),
                npc_id: entry.npc_id(),
            }
        } else {
            ActorKind::Monster(entry.combat)
        },
        name: &entry.name,
        standing_sprite: &entry.standing_sprite,
        walking_sprite: &entry.walking_sprite,
        attacking_sprite: &entry.attacking_sprite,
        dying_sprite: &entry.dying_sprite,
        variant: entry.variant,
        palette_id: entry.palette_id,
        ground_pos: Vec3::new(0., -160., -300.),
        hp: entry.hp,
        move_speed: 0.,
        sound_ids: [0; 4],
        tether_distance: 0.,
        attack_range: 0.,
        aggro_range: 0.,
        recovery_secs: 0.,
        can_fly: false,
        ai_type: &entry.ai_type,
        origin: Origin::Placed(0),
        native: Some(entry),
        group_id: 0,
        hostile: true,
    };
    let body = spawn_actor(&mut app.world_mut().commands(), &mut ctx, &params, None).unwrap();
    app.world_mut().flush();
    let mut entity = app.world_mut().entity_mut(body);
    let position = entity.get::<Transform>().unwrap().translation;
    entity.insert((Visibility::default(), GlobalTransform::from_translation(position)));
    entity.get_mut::<Actor>().unwrap().pending_loot =
        Some((openmm_data::save::inventory::rewards::LootItem::Fixed(301), false));
    assert!(entity.contains::<ActorDead>());
    let mut sheet = entity.get_mut::<SpriteSheet>().unwrap();
    let (w, h) = sheet.state_dimensions[3];
    let last = sheet.state_masks[3].last().unwrap().clone();
    sheet.current_state = 3;
    sheet.current_mask = Some(last[0].clone());
    for mask in &last {
        if family == "Goblin" {
            // The old three probes missed all five facing masks on this frame.
            assert!([0.25, 0.5, 0.75].into_iter().all(|v| !mask.test(0.5, v)));
        }
        let hit = search_body(mask, position, Vec3::X * (w * 0.5), h * 0.5, |point| {
            let ray = point.normalize();
            billboard_hit_test(Vec3::ZERO, ray, position, Quat::IDENTITY, w * 0.5, h * 0.5, Some(mask))
        });
        assert!(hit.is_some());
    }
    let pad = app.world_mut().spawn(Gamepad::default()).id();
    let press = |app: &mut App| {
        if let Some(button) = button {
            let mut pad = app.world_mut().get_mut::<Gamepad>(pad).unwrap();
            pad.digital_mut().reset_all();
            pad.digital_mut().press(button);
        } else {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(KeyCode::Space);
        }
        app.update();
    };
    let count = |app: &App| app.world().resource::<WorldState>().game_vars.item_count(301);
    if entry.is_npc() {
        assert_eq!(app.world().get::<NpcInteractable>(body).unwrap().name, entry.name);
        // The same target while alive and peaceful must neither talk nor yield its item.
        let mut entity = app.world_mut().entity_mut(body);
        entity.remove::<ActorDead>();
        let mut actor = entity.get_mut::<Actor>().unwrap();
        actor.hp = 1;
        actor.hostile = false;
        entity.get_mut::<SpriteSheet>().unwrap().current_mask = None;
        press(&mut app);
        assert!(app.world_mut().resource_mut::<EventQueue>().pop().is_none());
        assert_eq!(count(&app), 0);
        // Confirm this ray can talk to a speaker in the same position.
        app.world_mut().get_mut::<NpcInteractable>(body).unwrap().npc_id = 1;
        press(&mut app);
        let event = app.world_mut().resource_mut::<EventQueue>().pop().unwrap();
        assert!(matches!(
            event.steps[0].event,
            openmm_data::evt::GameEvent::SpeakNPC { npc_id: 1 }
        ));
        let mut entity = app.world_mut().entity_mut(body);
        entity.get_mut::<NpcInteractable>().unwrap().npc_id = 0;
        entity.insert(ActorDead);
        entity.get_mut::<Actor>().unwrap().hp = 0;
        entity.get_mut::<SpriteSheet>().unwrap().current_mask = Some(last[0].clone());
    }
    app.insert_resource(OccluderFaces::new(vec![
        crate::mm6::game::map::indoor::OccluderFaceInfo {
            normal: Vec3::Z,
            plane_dist: -100.,
            vertices: vec![
                Vec3::new(-200., -200., -100.),
                Vec3::new(200., -200., -100.),
                Vec3::new(200., 200., -100.),
                Vec3::new(-200., 200., -100.),
            ],
        },
    ]));
    press(&mut app);
    assert_eq!(count(&app), 0);
    use crate::mm6::game::events::reactions::{Kind, Reaction};
    assert!(app.world().resource::<Messages<Reaction>>().is_empty());
    app.world_mut().remove_resource::<OccluderFaces>();
    // A full active pack must pass both the item and its reaction to the next member.
    use openmm_data::save::character::{CHARACTER_SIZE, SaveCharacter};
    let mut empty = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
    let mut full = empty.clone();
    while full.receive_item(assets.assets(), 301) {}
    empty.hp = 10;
    let mut save = app.world_mut().resource_mut::<crate::mm6::game::save::ActiveSave>();
    save.party.characters[2] = full;
    save.party.characters[3] = empty;
    app.world_mut().resource_mut::<Party>().active = 2;
    press(&mut app);
    assert_eq!(count(&app), 1);
    let events = app
        .world_mut()
        .resource_mut::<Messages<Reaction>>()
        .drain()
        .collect::<Vec<_>>();
    assert!(matches!(
        events.as_slice(),
        [Reaction {
            member: 3,
            kind: Kind::Animation(60)
        }]
    ));
    assert!(app.world().get::<Actor>(body).is_none());
    press(&mut app);
    assert!(app.world().resource::<Messages<Reaction>>().is_empty());
    assert_eq!(count(&app), 1);
}

#[test]
#[ignore = "installed New Sorpigal wall, item and object tables"]
fn empty_world_click_throws_the_wall_scroll_and_pickup_preserves_it() {
    use crate::mm6::{
        assets::GameAssets,
        game::{
            actors::projectile::DropItem,
            save::{ActiveSave, campaign_tests::campaign},
            state::WorldState,
            ui::{UiMode, game_input_active},
        },
        screens::runtime::ScreenLayers,
    };
    use openmm_data::save::inventory::equipment::Location;
    let mut app = campaign();
    let w = app.world_mut();
    let map = openmm_data::odm::Odm::load(w.resource::<GameAssets>().assets(), "oute3.odm").unwrap();
    assert!(
        map.bsp_models
            .iter()
            .flat_map(|m| &m.faces)
            .any(|f| f.cog_trigger_id == 225 && !f.is_invisible())
    );
    w.resource_scope(|w, mut queue: Mut<EventQueue>| {
        queue.push_all(225, w.resource::<MapEvents>().evt.as_ref().unwrap())
    });
    app.update();
    let item = app.world().resource::<ActiveSave>().party.inspect_cursor().unwrap();
    assert_eq!(item.id, 220);
    app.init_resource::<EntitySpatialIndex>()
        .init_resource::<GameConfig>()
        .init_resource::<ScreenLayers>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .add_systems(Update, world_interact_system.run_if(game_input_active));
    let w = app.world_mut();
    w.spawn((PlayerCamera, Camera::default(), GlobalTransform::IDENTITY));
    w.resource_mut::<ButtonInput<MouseButton>>().press(MouseButton::Left);
    w.resource_mut::<UiState>().mode = UiMode::NpcDialogue;
    app.update();
    assert_eq!(app.world().resource::<ActiveSave>().party.inspect_cursor(), Some(item));
    app.world_mut().resource_mut::<UiState>().mode = UiMode::World;
    app.update();
    let w = app.world_mut();
    assert_eq!(w.resource::<ActiveSave>().party.cursor_item(), None);
    assert_eq!(w.resource::<WorldState>().game_vars.item_count(220), 0);
    let entity = w.query_filtered::<Entity, With<DropItem>>().single(w).unwrap();
    w.entity_mut(entity)
        .insert(GlobalTransform::from_translation(Vec3::NEG_Z * 120.));
    app.update();
    let w = app.world();
    assert!(w.get::<DropItem>(entity).is_none());
    assert_eq!(w.resource::<WorldState>().game_vars.item_count(220), 1);
    let c = &w.resource::<ActiveSave>().party.characters[0];
    assert!(
        (0..openmm_data::save::character::SaveCharacter::PACK_CELLS)
            .any(|i| c.inspect_item(Location::Pack(i)) == Some(item))
    );
}
