//! D02 contains one placed monster. Spawn the DLV roster separately from
//! random encounters so a searched queen stays removed through later visits.
use super::*;
use crate::mm6::{
    game::{
        actors::{Actor, combat::ActorDead},
        player::Player,
        spawn::SpawnCtx,
        state::tick::GameTickConfig,
    },
    prepare::loading::PreparedIndoorWorld,
};

const PROOF: u16 = 481;

fn spawn(w: &mut World) -> Option<Entity> {
    let save = w.resource::<ActiveSave>();
    assert_eq!(save.map_name.filename(), "d02.blv");
    let roster = w.resource::<PreparedIndoorWorld>().placed_actors.as_ref().unwrap();
    let [queen] = roster.get_actors() else {
        panic!("Expected one placed D02 actor");
    };
    assert_eq!(queen.name, "Queen Spider");
    assert_eq!(queen.source_index, 0);
    let mut ctx = SpawnCtx {
        actors: save.actors_on(&save.map_name),
        game_assets: w.resource(),
        images: &mut default(),
        meshes: &mut default(),
        sprite_materials: &mut default(),
        sprite_cache: &mut default(),
        billboard_shadows: false,
        actor_shadows: false,
    };
    let mut queue = CommandQueue::default();
    indoor::spawn_indoor_monsters(
        &mut Commands::new(&mut queue, w),
        &mut ctx,
        w.resource(),
        Some(roster),
        None,
    );
    queue.apply(w);
    w.query::<(Entity, &actors::Origin)>()
        .iter(w)
        .find_map(|(id, origin)| (*origin == actors::Origin::Placed(0)).then_some(id))
}

pub(super) fn verify_removed(w: &mut World) {
    let save = w.resource::<ActiveSave>();
    assert!(save.actors_on(&save.map_name).unwrap()[&actors::Origin::Placed(0)].removed);
    assert!(spawn(w).is_none());
}

pub(super) fn defeat(w: &mut World, walker: &mut walk::Walker) {
    assert!(!owns(w, PROOF));
    let target = spawn(w).expect("queen absent on first visit");
    assert_eq!(w.get::<Actor>(target).unwrap().hp, 50);
    let player = w.query_filtered::<Entity, With<Player>>().single(w).unwrap();
    let attack = fight::combat_controls(w);
    w.init_resource::<GameTickConfig>();
    #[cfg(feature = "perf_log")]
    w.init_resource::<crate::mm6::screens::debug::perf_log::PerfCounters>();
    let xp = w.resource::<Party>().members.each_ref().map(|m| m.experience);
    for _ in 0..32 * 60 {
        w.resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(1. / 32.));
        w.resource_mut::<GameTickConfig>().tick += 1;
        w.run_schedule(FixedUpdate);
        let tf = *w.get::<Transform>(target).unwrap();
        *w.get_mut::<GlobalTransform>(target).unwrap() = tf.into();
        let eye = w.get::<Transform>(player).unwrap().translation;
        w.get_mut::<Transform>(player).unwrap().look_at(tf.translation, Vec3::Y);
        let alive = w.get::<Actor>(target).unwrap().hp > 0;
        if w.get::<ActorDead>(target).is_some() && eye.distance(tf.translation) < 400. {
            assert!(!w.resource_mut::<indoor::OccluderFaces>().blocked(eye, tf.translation));
            assert!(
                w.resource::<Party>()
                    .members
                    .iter()
                    .zip(xp)
                    .any(|(m, old)| m.experience > old)
            );
            w.entity_mut(target).insert(Visibility::Inherited);
            let feet = tf.translation - Vec3::Y * w.get::<Actor>(target).unwrap().sprite_half_height;
            super::super::expedition::interact(
                w,
                Transform::from_translation(eye).looking_at(feet, Vec3::Y),
                KeyCode::Space,
            );
            assert!(owns(w, PROOF));
            assert_eq!(w.resource::<WorldState>().game_vars.item_count(PROOF.into()), 1);
            assert!(w.get::<Actor>(target).is_none());
            return;
        }
        // Fight at the edge of melee reach. Standing still through the
        // full real-time recovery lets the queen wipe a level-one party.
        let distance = w.get::<Actor>(target).unwrap().party_distance(
            tf.translation,
            eye,
            w.resource::<PlayerSettings>().eye_height,
        );
        if alive && distance < 365. {
            let mut keys = w.resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::ArrowUp);
            keys.press(KeyCode::ArrowDown);
            walker.advance(w);
            let mut keys = w.resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::ArrowDown);
            keys.press(KeyCode::ArrowUp);
        } else if distance > 395. || (!alive && eye.distance(tf.translation) >= 400.) {
            walker.advance(w);
        } else {
            w.run_system_once(crate::mm6::game::state::time::advance_game_time)
                .unwrap();
        }
        if alive && distance <= 395. {
            w.write_message(attack);
        }
        w.run_schedule(Update);
        w.run_schedule(PostUpdate);
    }
    panic!("Queen survived, hp {}", w.get::<Actor>(target).unwrap().hp);
}

#[test]
#[ignore = "uses the installed D02 roster, sprites, equipment and geometry"]
fn queen_spider_carries_proof_once_across_reload() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.finish_creation(&assets, true).unwrap();
    save.update_map(&MapName::try_from("d02.blv").unwrap());
    let mut w = start(save, assets);
    inside::prepare(&mut w);
    let eye = w.resource::<PlayerSettings>().eye_height;
    let mut walker = walk::Walker::new(&mut w, Vec3::new(-29180., -2201. + eye, 10240.));
    defeat(&mut w, &mut walker);
    walker.finish(&mut w);
    let mut copies = Copies::default();
    let mut w = reload(w, &mut copies);
    inside::prepare(&mut w);
    verify_removed(&mut w);
    assert!(owns(&w, PROOF));
    assert_eq!(w.resource::<WorldState>().game_vars.item_count(PROOF.into()), 1);
}
