//! D02's Queen Spider is in front of the double door. The direct route through
//! the central stairs and caverns needs no side-room or treasure switches.
use super::{walk::Walker, *};

// Steering targets in horizontal engine coordinates. Height comes from the
// live player controller, including on the stacked passages near the nest.
const TRAIL: &[(i32, i32)] = &[
    // Staircase and switchbacks.
    (16384, 18800),
    (16384, 17400),
    (16384, 14400),
    (16384, 13800),
    (17216, 12400),
    (17216, 11000),
    (18048, 9800),
    (18048, 8500),
    (18880, 7400),
    (18880, 5900),
    (19712, 4700),
    (19712, 4000),
    // West through the caves, keeping clear of the north branch.
    (18500, 1700),
    (18000, -3400),
    (17300, -5100),
    (14000, -5650),
    (9500, -6250),
    (7500, -6450),
    (5800, -4650),
    (4000, -3550),
    (800, -2750),
    (-1200, -2000),
    (-5450, -2750),
    (-6400, -2000),
    (-7400, 1300),
    (-8350, 1900),
    (-10600, 2350),
    (-11700, 3200),
    (-12000, 5000),
    (-15400, 5250),
    (-16300, 5350),
    (-16900, 5550),
    (-17400, 5850),
    (-17500, 6200),
    // Down the ramp and through the narrow bend into the nest.
    (-17600, 7040),
    (-18448, 8000),
    (-21648, 8000),
    (-21968, 8128),
    (-22592, 8256),
    (-22656, 8752),
    (-22928, 9056),
    (-23024, 9696),
    (-23600, 10176),
    (-24240, 10240),
    (-29200, 10240),
];

pub(super) fn round_trip(w: &mut World, encounter: impl FnOnce(&mut World, &mut Walker)) {
    inside::prepare(w);
    let height = w.resource::<PlayerSettings>().eye_height;
    let spawn = w.resource::<ActiveSave>().spawn_position;
    assert_eq!(spawn, Vec3::new(16406., 865., 19669.));
    let mut walker = Walker::new(w, spawn + height * Vec3::Y);
    let walk = |w: &mut World, walker: &mut Walker, &(x, z): &(i32, i32)| {
        let eye = walker.towards(w, vec2(x as f32, z as f32));
        assert!(eye.y - height >= -2232., "fell below D02 at {eye:?}");
        eye
    };
    let mut eye = spawn;
    for step in TRAIL {
        eye = walk(w, &mut walker, step);
    }
    let queen = Vec3::new(-29280., -2201., 10240.);
    assert!((eye - height * Vec3::Y).distance(queen) < 100., "off target at {eye:?}");
    encounter(w, &mut walker);
    for step in TRAIL.iter().rev().skip(1) {
        walk(w, &mut walker, step);
    }
    let exit = walker.towards(w, spawn.xz());
    assert!(
        (exit.y - height - spawn.y).abs() < 24.,
        "missed exit stairs at {exit:?}"
    );
    let hit = inside::aimed_event(w, exit, 50);
    walker.finish(w);
    inside::record(w, exit, Vec3::Z);
    local(w, hit);
}

#[test]
#[ignore = "uses the installed Abandoned Temple cave geometry"]
fn temple_shortcut_cannot_walk_out_of_the_dungeon() {
    use crate::mm6::game::{
        map::collision::{BuildingColliders, MAX_STEP_UP},
        player::Player,
    };
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.finish_creation(&assets, true).unwrap();
    let mut w = start(save, assets);
    local(&mut w, 102);
    cross(&mut w, "d02.blv");
    inside::prepare(&mut w);

    // Reproduce a diagonal shortcut into the inside of the bend on the way
    // out of the nest. The caverns end here, with no lower floor to land on.
    let height = w.resource::<PlayerSettings>().eye_height;
    let eye = Vec3::new(-22605.783, -2201. + height, 9753.125);
    let goal = Vec3::new(-22000., eye.y, 8100.);
    let player = w.spawn((Player, Transform::from_translation(eye))).id();
    let mut walker = Walker::attach(&mut w, player);
    for _ in 0..300 {
        let mut transform = w.get_mut::<Transform>(player).unwrap();
        let delta = goal - transform.translation;
        transform.look_to(Vec3::new(delta.x, 0., delta.z), Vec3::Y);
        w.resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f64(1. / 60.));
        walker.advance(&mut w);
        let at = w.get::<Transform>(player).unwrap().translation;
        assert!(
            w.resource::<BuildingColliders>()
                .floor_height_at(at.x, at.z, at.y - height, MAX_STEP_UP)
                .is_some(),
            "walked beyond the last D02 floor at {at:?}"
        );
    }
    let stopped = walker.finish(&mut w);
    assert!(stopped.xz().distance(eye.xz()) > 100., "party didn't move");
}

#[test]
#[ignore = "installed D02 event script and projectile descriptors"]
fn temple_sparks_are_silent_at_entry_but_still_fire() {
    use crate::mm6::game::{
        actors::projectile::{Flight, step_traps},
        events::scripting::advance_map_timers,
        map::collision::BuildingColliders,
        player::Player,
        sound::{
            SoundManager,
            effects::{PlayOnceSoundEvent, SoundSource, mix_once},
        },
    };
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.finish_creation(&assets, true).unwrap();
    let mut w = start(save, assets);
    local(&mut w, 102);
    cross(&mut w, "d02.blv");
    let blv = Blv::load(w.resource::<GameAssets>().assets(), "d02.blv").unwrap();
    assert!(blv.faces.iter().all(|face| face.event_id != 30));
    assert!(blv.decorations.iter().all(|deco| deco.event != 30));
    inside::prepare(&mut w);
    let eye = w.resource::<ActiveSave>().spawn_position + w.resource::<PlayerSettings>().eye_height * Vec3::Y;
    let player = w.spawn((Player, Transform::from_translation(eye))).id();
    w.insert_resource(SoundManager::from_game_assets(w.resource()).unwrap());
    w.init_resource::<Assets<AudioSource>>();
    w.init_resource::<Messages<PlayOnceSoundEvent>>();
    w.resource_mut::<Messages<PlayUiSoundEvent>>().clear();
    let fire = |w: &mut World| {
        advance_map_timers(w, 9.);
        assert!(w.resource_mut::<EventQueue>().pop().is_none());
        advance_map_timers(w, 1.);
        w.run_system_once(process_events).unwrap();
        assert!(w.resource::<Messages<PlayUiSoundEvent>>().is_empty());
        let messages = w.resource::<Messages<PlayOnceSoundEvent>>();
        assert_eq!(messages.len(), 4);
        assert!(
            messages
                .iter_current_update_messages()
                .all(|s| s.source == SoundSource::Event && s.sound_id == 11030)
        );
        mix_once(w);
        w.query_filtered::<&Transform, With<AudioPlayer>>()
            .iter(w)
            .map(|t| t.translation)
            .collect::<Vec<_>>()
    };
    let health = |w: &World| w.resource::<Party>().members.each_ref().map(|m| m.hp);
    let initial = health(&w);
    assert!(fire(&mut w).is_empty());
    let origins: Vec<_> = w
        .query_filtered::<&Transform, With<Flight>>()
        .iter(&w)
        .map(|t| t.translation)
        .collect();
    assert_eq!(origins.len(), 12);
    let events = w.resource::<MapEvents>().evt.as_ref().unwrap();
    for step in &events.events[&30][1..] {
        let openmm_data::evt::GameEvent::CastSpell {
            from_x, from_y, from_z, ..
        } = step.event
        else {
            panic!()
        };
        assert_eq!(
            origins
                .iter()
                .filter(|&&p| super::super::bevy_to_mm6_position(p) == [from_x, from_y, from_z])
                .count(),
            3
        );
    }
    step_traps(&mut w);
    assert_eq!(w.query_filtered::<&Mesh3d, With<Flight>>().iter(&w).count(), 12);
    for _ in 1..192 {
        step_traps(&mut w);
    }
    assert_eq!(health(&w), initial);
    assert_eq!(w.query::<&Flight>().iter(&w).count(), 0);
    for origin in &origins {
        assert!(w.resource_mut::<indoor::OccluderFaces>().blocked(eye, *origin));
    }
    // Stand on the chamber floor in the path of a descending spark.
    // Use unprotected characters to avoid random resistance rolls.
    for c in &mut w.resource_mut::<ActiveSave>().party.characters {
        c.resistances.fill(0);
        c.resistance_bonuses.fill(0);
        c.base_stats[6] = 13;
        c.stat_bonuses[6] = 0;
    }
    let at = origins[0] + Vec3::new(700., 0., 105.);
    let floor = w
        .resource::<BuildingColliders>()
        .floor_height_at(at.x, at.z, at.y, 64.)
        .unwrap();
    let near = at.with_y(floor + w.resource::<PlayerSettings>().eye_height);
    assert!(!w.resource_mut::<indoor::OccluderFaces>().blocked(near, origins[1]));
    w.get_mut::<Transform>(player).unwrap().translation = near;

    let heard = fire(&mut w);
    // Four requests share MM6 channels 10 through 12.
    assert_eq!(heard.len(), 3);
    assert!(heard.iter().all(|s| origins.iter().any(|o| o.xz() == s.xz())));
    for _ in 0..192 {
        step_traps(&mut w);
    }
    let after = health(&w);
    let mut losses: [i16; 4] = std::array::from_fn(|i| initial[i] - after[i]);
    losses.sort();
    assert_eq!(losses, [0, 0, 0, 12]);

    // Saving after a volley must not turn a repeating timer into a one-shot.
    let mut copies = Copies::default();
    let mut restored = reload(w, &mut copies);
    restored.spawn((Player, Transform::from_translation(eye)));
    advance_map_timers(&mut restored, 10.);
    restored.run_system_once(process_events).unwrap();
    assert_eq!(restored.query::<&Flight>().iter(&restored).count(), 12);
}
