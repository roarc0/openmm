//! Walk the party that actually unlocked D01 down its stairs, through the
//! first sliding door, and back. Keep the rendering-free test on the same
//! geometry, input and picking paths as an interactive dungeon visit.
use super::{walk::Walker, *};
use crate::{
    game::{interaction::clickable::Faces, map::coords::bevy_to_mm6_direction},
    prepare::loading::{LoadingProgress, PreparedIndoorWorld, step_build_models},
};

pub(super) fn prepare(w: &mut World) {
    let save = w.resource::<ActiveSave>();
    let request = LoadRequest {
        map_name: save.map_name.clone(),
        spawn_position: Some(save.spawn_position.into()),
        spawn_yaw: Some(save.spawn_yaw),
    };
    let assets = w.resource::<GameAssets>();
    let mut progress = LoadingProgress::default();
    progress.blv = Some(Blv::load(assets.assets(), &request.map_name.filename()).unwrap());
    let mut queue = CommandQueue::default();
    step_build_models(
        &mut progress,
        assets,
        &request,
        &mut Commands::new(&mut queue, w),
        save,
        w.get_resource::<WorldState>(),
    );
    queue.apply(w);
    let doors = w.remove_resource::<BlvDoors>().unwrap();
    indoor::install_geometry(
        &mut Commands::new(&mut queue, w),
        w.resource::<PreparedIndoorWorld>(),
        doors,
    );
    queue.apply(w);
}

pub(super) fn pick(w: &mut World, origin: Vec3, ray: Vec3) -> Option<u16> {
    let limit = w
        .resource_mut::<indoor::OccluderFaces>()
        .min_hit_t_max(origin, ray, 512.);
    w.resource::<Faces>()
        .faces
        .iter()
        .filter_map(|f| f.hit_distance(origin, ray, limit).map(|t| (t, f.event_id)))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, event)| event)
}

fn retract(w: &mut World, landing: Vec3, ray: Vec3, corridor: Vec3, id: u16) {
    let door = pick(w, landing, ray).expect("door in reach");
    assert_eq!(door, id);
    assert!(w.resource_mut::<indoor::OccluderFaces>().blocked(landing, corridor));
    local(w, door);
    assert_eq!(pose(w, u32::from(id)), DoorState::Closing);
    // MM6's displaced pose is named Closed, even for this retracting panel.
    // D01 door 3 takes exactly five seconds. Accumulating float ticks can
    // leave the final frame a fraction of a millisecond short.
    let door = w
        .resource::<BlvDoors>()
        .doors
        .iter()
        .find(|d| d.door_id == u32::from(id))
        .unwrap();
    let ticks = (60. * door.move_length as f32 / door.close_speed as f32).ceil() as u32;
    for _ in 0..=ticks {
        if pose(w, u32::from(id)) == DoorState::Closed {
            break;
        }
        w.resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(1. / 60.));
        w.run_system_once(indoor::door_animation_system).unwrap();
    }
    assert_eq!(pose(w, u32::from(id)), DoorState::Closed, "door {id}");
    assert!(!w.resource_mut::<indoor::OccluderFaces>().blocked(landing, corridor));
    assert_eq!(pick(w, landing, ray), None, "retracted door still catches clicks");
}

pub(super) fn button(w: &mut World, eye: Vec3, event: u16) {
    let id = aimed_event(w, eye, event);
    local(w, id);
}

pub(super) fn aimed_event(w: &mut World, eye: Vec3, event: u16) -> u16 {
    // Aim at the original BLV polygon, then let the same
    // reach, occlusion and nearest-polygon checks as a world click decide.
    let centers: Vec<_> = w
        .resource::<Faces>()
        .faces
        .iter()
        .filter(|f| f.event_id == event)
        .map(|f| f.center())
        .collect();
    for center in &centers {
        if let Some(hit) = pick(w, eye, (*center - eye).normalize())
            && hit == event
        {
            return hit;
        }
    }
    panic!("no visible face for {event} from {eye:?}, targets {centers:?}");
}

const JUNCTION: Vec2 = Vec2::new(601., -4864.);
const KEYPAD: Vec2 = Vec2::new(1970., -4864.);

fn arrive(w: &mut World) -> (Walker, Vec3) {
    prepare(w);
    let save = w.resource::<ActiveSave>();
    let spawn = save.spawn_position;
    assert_eq!(spawn, Vec3::new(601., 177., -6871.));
    assert_eq!(bevy_to_mm6_direction(save.spawn_yaw), 1400);
    let eye = w.resource::<PlayerSettings>().eye_height;
    let start = spawn + Vec3::Y * eye;
    (Walker::new(w, start), start)
}

pub(super) fn enter(w: &mut World) {
    let (mut walker, start) = arrive(w);
    let eye = w.resource::<PlayerSettings>().eye_height;
    assert_eq!(pick(w, start, Vec3::Z), None, "door out of reach from entrance");
    let landing = walker.towards(w, Vec2::new(601., -6200.));
    assert!((landing.y - eye).abs() < 1., "failed to descend stairs at {landing:?}");
    let corridor = Vec3::new(601., eye, -5700.);
    retract(w, landing, Vec3::Z, corridor, 1);
    let through = walker.towards(w, corridor.xz());
    assert!(through.distance(corridor) < 16.);
    walker.towards(w, JUNCTION);
    let approach = walker.towards(w, Vec2::new(900., -4864.));
    retract(w, approach, Vec3::X, Vec3::new(1300., eye, -4864.), 17);
    super::fight::guard_room(w, &mut walker);
    let keypad = walker.towards(w, KEYPAD);
    button(w, keypad, 20);
    walker.finish(w);
    // Save when the key was actually pressed, while door 55 is moving.
    record(w, keypad, Vec3::X);
}

pub(super) fn record(w: &mut World, position: Vec3, facing: Vec3) {
    let feet = position - Vec3::Y * w.resource::<PlayerSettings>().eye_height;
    let transform = Transform::from_translation(feet).looking_to(facing, Vec3::Y);
    w.resource_mut::<ActiveSave>().update_from_transform(&transform);
}

/// Reload the exact checkpoint position. The first restart resumes at the
/// puzzle, the second at the top of the stairs with the code in our pack.
pub(super) fn exit(w: &mut World, from_panel: bool) {
    prepare(w);
    let eye = w.resource::<PlayerSettings>().eye_height;
    let mut position = w.resource::<ActiveSave>().spawn_position + Vec3::Y * eye;
    if from_panel {
        assert!(position.xz().distance(KEYPAD) < 14., "panel checkpoint at {position:?}");
        let mut walker = Walker::new(w, position);
        walker.towards(w, JUNCTION);
        walker.towards(w, Vec2::new(601., -6871.));
        position = walker.finish(w);
    }
    let entrance = Vec3::new(601., 177. + eye, -6871.);
    assert!(
        position.distance(entrance) < 24.,
        "did not climb entrance stairs: {position:?}"
    );
    let hit = pick(w, position, Vec3::NEG_Z);
    assert_eq!(hit, Some(51));
    local(w, hit.unwrap());
    unload(w);
}

pub(super) fn unload(w: &mut World) {
    w.remove_resource::<PreparedIndoorWorld>();
    w.remove_resource::<crate::game::map::collision::BuildingColliders>();
    w.remove_resource::<indoor::DoorColliders>();
    w.remove_resource::<indoor::OccluderFaces>();
    w.remove_resource::<indoor::TouchTriggerFaces>();
    w.remove_resource::<Faces>();
}

/// Walk back to the keypad after reloading the campaign. Both passages
/// must have stayed open, including their collision and interaction geometry.
pub(super) fn panel(w: &mut World) -> Vec3 {
    let (mut walker, _) = arrive(w);
    assert_eq!(pose(w, 1), DoorState::Closed);
    assert_eq!(pose(w, 17), DoorState::Closed);
    super::fight::verify_guards(w);
    let landing = walker.towards(w, Vec2::new(601., -6200.));
    assert_eq!(pick(w, landing, Vec3::Z), None);
    walker.towards(w, JUNCTION);
    let approach = walker.towards(w, Vec2::new(900., -4864.));
    assert_eq!(pick(w, approach, Vec3::X), None);
    walker.towards(w, KEYPAD);
    walker.finish(w)
}

/// Backtrack from the keypad to the west passage and follow the two BLV
/// ramps into the lower vault. Door 9 covers the recess holding chest 1.
pub(super) fn loot_and_return(w: &mut World, keypad: Vec3) {
    let mut walker = Walker::new(w, keypad);
    let eye = w.resource::<PlayerSettings>().eye_height;
    let hall = Vec2::new(601., -6400.);
    let upper = Vec2::new(-192., -6400.);
    let bend = Vec2::new(-192., -5248.);
    let lower = Vec2::new(-1216., -5248.);
    let vault = Vec2::new(-1216., -5760.);
    let aisle = Vec2::new(-1856., -5760.);
    walker.towards(w, JUNCTION);
    walker.towards(w, hall);
    let top = walker.towards(w, upper);
    retract(w, top, Vec3::Z, Vec3::new(-192., eye, -6100.), 2);
    walker.towards(w, bend);
    walker.towards(w, lower);
    let base = walker.towards(w, vault);
    assert!((base.y - eye + 512.).abs() < 1., "vault floor at {base:?}");
    retract(w, base, Vec3::NEG_X, Vec3::new(-1680., base.y, -5760.), 3);
    walker.towards(w, aisle);
    let recess = walker.towards(w, Vec2::new(-1856., -4544.));
    retract(w, recess, Vec3::NEG_X, Vec3::new(-2160., recess.y, -4544.), 9);
    let chest = aimed_event(w, recess, 41);
    take_from_chest(w, chest, 1, 543);
    close_chest(w);
    for waypoint in [aisle, vault, lower, bend, upper, hall, Vec2::new(601., -6871.)] {
        walker.towards(w, waypoint);
    }
    let back = walker.finish(w);
    assert_eq!(pick(w, back, Vec3::NEG_Z), Some(51));
    record(w, back, Vec3::NEG_Z);
}

pub(super) fn close_chest(w: &mut World) {
    w.remove_resource::<chest::Open>();
    w.resource_mut::<ScreenLayers>().order.retain(|name| name != "chest");
    // Closing a chest must also return mouse capture to the player.
    use bevy::window::{CursorOptions, PrimaryWindow};
    w.run_system_once(
        |mut ui: ResMut<UiState>, mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>| {
            crate::game::ui::set_ui_mode(&mut ui, &mut cursor, UiMode::World);
        },
    )
    .unwrap();
}
