//! Walk the party that actually unlocked D01 down its stairs, through the
//! first sliding door, and back. Keep the rendering-free test on the same
//! geometry, input and picking paths as an interactive dungeon visit.
use super::{walk::Walker, *};
use crate::{
    game::{interaction::clickable::Faces, map::coords::bevy_to_mm6_direction},
    prepare::loading::{LoadingProgress, PreparedIndoorWorld, step_build_models},
};

fn prepare(w: &mut World) {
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

fn pick(w: &mut World, origin: Vec3, ray: Vec3) -> Option<u16> {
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

pub(super) fn enter(w: &mut World) {
    prepare(w);
    let save = w.resource::<ActiveSave>();
    let spawn = save.spawn_position;
    assert_eq!(spawn, Vec3::new(601., 177., -6871.));
    assert_eq!(bevy_to_mm6_direction(save.spawn_yaw), 1400);
    let eye = w.resource::<PlayerSettings>().eye_height;
    let start = spawn + Vec3::Y * eye;
    let mut walker = Walker::new(w, start);
    assert_eq!(pick(w, start, Vec3::Z), None, "door out of reach from entrance");
    let landing = walker.towards(w, Vec2::new(601., -6200.));
    assert!((landing.y - eye).abs() < 1., "failed to descend stairs at {landing:?}");
    let door = pick(w, landing, Vec3::Z).expect("first door in reach");
    assert_eq!(door, 1);
    let corridor = Vec3::new(601., eye, -5700.);
    assert!(w.resource_mut::<indoor::OccluderFaces>().blocked(landing, corridor));
    local(w, door);
    assert_eq!(pose(w, 1), DoorState::Closing);
    // MM6's displaced pose is named Closed, even for this retracting panel.
    for _ in 0..300 {
        if pose(w, 1) == DoorState::Closed {
            break;
        }
        w.resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(1. / 60.));
        w.run_system_once(indoor::door_animation_system).unwrap();
    }
    assert_eq!(pose(w, 1), DoorState::Closed);
    assert!(!w.resource_mut::<indoor::OccluderFaces>().blocked(landing, corridor));
    assert_eq!(pick(w, landing, Vec3::Z), None, "retracted door still catches clicks");
    let through = walker.towards(w, corridor.xz());
    assert!(through.distance(corridor) < 16.);
    let back = walker.towards(w, start.xz());
    assert!(back.distance(start) < 24., "did not climb entrance stairs: {back:?}");
    assert_eq!(pick(w, back, Vec3::NEG_Z), Some(51));
    walker.finish(w);
}
