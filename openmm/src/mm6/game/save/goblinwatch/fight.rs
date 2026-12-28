//! Exercise the HUD attack binding without supplying a target, damage or death.
use super::*;
use crate::mm6::{
    game::{
        actors::{
            Actor,
            combat::{ActorDead, DyingTimer},
        },
        events::scripting::spawn_pending_groups,
        player::{
            Player,
            party::turns::{self, Round},
        },
    },
    screens::{
        Screen,
        runtime::ScreenActions,
        scripting::{Action, parse_action},
    },
};
use bevy::ecs::schedule::Schedules;

fn frame(w: &mut World, attack: turns::Command) {
    w.resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs_f32(1. / 32.));
    w.write_message(attack);
    w.run_schedule(Update);
    w.run_schedule(PostUpdate);
}

pub(super) fn defeat_target(w: &mut World, target: Entity) {
    combat_controls(w);
    for _ in 0..32 * 60 {
        if w.get::<Actor>(target).unwrap().hp == 0 {
            return;
        }
        frame(w, turns::Command::Attack(Some(target)));
    }
    panic!("ambusher survived one minute of timed attacks");
}

fn health(w: &mut World) -> std::collections::BTreeMap<actors::Origin, i16> {
    w.query::<(&actors::Origin, &Actor)>()
        .iter(w)
        .map(|(&id, a)| (id, a.hp))
        .collect()
}

fn recovery(w: &World) -> [i16; 4] {
    w.resource::<ActiveSave>()
        .party
        .characters
        .each_ref()
        .map(|c| c.recovery_delay)
}

pub(super) fn combat_controls(w: &mut World) -> turns::Command {
    let hud: Screen = ron::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/mm6/screens/playing.ron"
    )))
    .unwrap();
    let Action::Party(attack @ turns::Command::Attack(None)) = parse_action(&hud.keys["A"][0]) else {
        panic!("A must use the live aim path");
    };
    w.init_resource::<Round>();
    if w.contains_resource::<Messages<ScreenActions>>() {
        return attack;
    }
    w.init_resource::<Messages<ScreenActions>>();
    w.resource_mut::<Schedules>().add_systems(Update, turns::update);
    attack
}

fn defeat_ambusher(w: &mut World) {
    let attack = combat_controls(w);
    // No render app runs TransformPlugin in this world. Propagate every
    // sprite so aim sees the entire group instead of an isolated victim.
    for (tf, mut global) in w
        .query_filtered::<(&Transform, &mut GlobalTransform), With<Actor>>()
        .iter_mut(w)
    {
        *global = GlobalTransform::from(*tf);
    }
    let player = w.query_filtered::<Entity, With<Player>>().single(w).unwrap();
    let facing = w.get::<Transform>(player).unwrap().rotation;
    let before = health(w);
    // Swing away from the pack first. Missing must still cost recovery and
    // select the next ready portrait before the party turns back to attack.
    w.get_mut::<Transform>(player).unwrap().rotation = Quat::from_rotation_y(std::f32::consts::PI);
    let first = w.resource::<Party>().active;
    frame(w, attack);
    assert!(health(w) == before);
    let delay = recovery(w)[first];
    assert!(delay > 0);
    w.get_mut::<Transform>(player).unwrap().rotation = facing;
    frame(w, attack);
    assert_ne!(w.resource::<Party>().active, first);
    assert!(recovery(w)[first] < delay);
    for _ in 0..32 * 60 {
        if w.query_filtered::<Entity, With<DyingTimer>>().iter(w).next().is_some() {
            return;
        }
        frame(w, attack);
    }
    panic!("No ambusher fell after one minute of attacks");
}

#[test]
#[ignore = "uses the installed New Sorpigal and Goblinwatch events, sprites and equipment"]
fn goblinwatch_attacks_rotate_and_persist() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.finish_creation(&assets, true).unwrap();
    let mut w = start(save, assets);
    assert_eq!(speak(&mut w), 3);
    topic(&mut w, 3, 4);
    local(&mut w, 101);
    cross(&mut w, "d01.blv");
    local(&mut w, 47);
    if !w.contains_resource::<chest::Open>() {
        local(&mut w, 47);
    }
    assert_eq!(w.resource::<chest::Open>().id, 7);
    spawn_pending_groups(&mut w);
    w.resource_mut::<UiState>().mode = UiMode::World;
    let xp = w.resource::<Party>().members.each_ref().map(|m| m.experience);

    // Stage at the outside edge of the spawned group. The first swing
    // faces +Z, away from all three. Aim back at the closest sprite.
    let (a, tf) = w
        .query::<(&Actor, &Transform)>()
        .iter(&w)
        .max_by(|(_, a), (_, b)| a.translation.z.total_cmp(&b.translation.z))
        .unwrap();
    let center = tf.translation;
    let eye = center
        + Vec3::new(
            0.,
            w.resource::<PlayerSettings>().eye_height - a.sprite_half_height,
            96.,
        );
    w.spawn((Player, Transform::from_translation(eye).looking_at(center, Vec3::Y)));
    defeat_ambusher(&mut w);
    let remaining = health(&mut w);
    assert_eq!(remaining.len(), 3);
    assert_eq!(remaining.values().filter(|&&hp| hp == 0).count(), 1);
    let earned = w.resource::<Party>().members.each_ref().map(|m| m.experience);
    assert!(earned.iter().zip(xp).any(|(new, old)| *new > old));

    let mut copies = Copies::default();
    let mut w = reload(w, &mut copies);
    local(&mut w, 47);
    spawn_pending_groups(&mut w);
    assert!(health(&mut w) == remaining);
    let corpse = w
        .query_filtered::<&actors::Origin, With<ActorDead>>()
        .single(&w)
        .unwrap();
    assert_eq!(remaining[corpse], 0);
    assert_eq!(w.resource::<Party>().members.each_ref().map(|m| m.experience), earned);
}

// Spawn the installed encounter around the D01 keypad, preserving the full
// roster indices so the checkpoint overlay uses the same keys as gameplay.
fn guards(w: &mut World) -> Vec<Entity> {
    use crate::mm6::{
        game::spawn::{SpawnCtx, actor::spawn_actor},
        prepare::loading::PreparedIndoorWorld,
    };
    w.run_system_once(
        |mut commands: Commands,
         prepared: Res<PreparedIndoorWorld>,
         save: Res<ActiveSave>,
         assets: Res<GameAssets>,
         mut images: ResMut<Assets<Image>>,
         mut meshes: ResMut<Assets<Mesh>>,
         mut materials: ResMut<Assets<crate::mm6::game::sprites::material::SpriteMaterial>>| {
            let mut ctx = SpawnCtx {
                actors: save.actors_on(&save.map_name),
                game_assets: &assets,
                images: &mut images,
                meshes: &mut meshes,
                sprite_materials: &mut materials,
                sprite_cache: &mut Default::default(),
                billboard_shadows: false,
                actor_shadows: false,
            };
            let mut ids = Vec::new();
            let mut removed = 0;
            for mon in prepared.resolved_actors.as_ref().unwrap().get_actors() {
                let params = indoor::monster_params(mon, actors::Origin::Generated(mon.source_index));
                if params.ground_pos.distance(Vec3::new(2048., 0., -4864.)) < 256. {
                    let searched = ctx
                        .actors
                        .and_then(|rows| rows.get(&params.origin))
                        .is_some_and(|row| row.removed);
                    let actor = spawn_actor(&mut commands, &mut ctx, &params, None);
                    assert_eq!(actor.is_none(), searched, "only searched bodies should be absent");
                    removed += usize::from(searched);
                    ids.extend(actor);
                }
            }
            assert_eq!(ids.len() + removed, 3);
            ids
        },
    )
    .unwrap()
}

pub(super) fn verify_guards(w: &mut World) {
    let ids = guards(w);
    // One search, with a possible second treasure roll left on the body.
    assert!((2..=3).contains(&ids.len()));
    for id in ids {
        assert_eq!(w.get::<Actor>(id).unwrap().hp, 0);
        assert!(w.get::<ActorDead>(id).is_some());
    }
}

pub(super) fn guard_room(w: &mut World, walker: &mut super::walk::Walker) {
    use crate::mm6::game::state::tick::GameTickConfig;
    let ids = guards(w);
    assert_eq!(ids.len(), 3);
    let player = w.query_filtered::<Entity, With<Player>>().single(w).unwrap();

    let xp = w.resource::<Party>().members.each_ref().map(|m| m.experience);
    let active = w.resource::<Party>().active;
    let attack = combat_controls(w);
    w.init_resource::<GameTickConfig>();
    #[cfg(feature = "perf_log")]
    w.init_resource::<crate::mm6::screens::debug::perf_log::PerfCounters>();
    // A windup can end in a miss. Let the guards land a real hit before
    // attacking, then check the corresponding portrait and save damage.
    let starting_hp = w.resource::<Party>().members.each_ref().map(|m| m.hp);
    let mut reactions = w.resource::<Messages<Reaction>>().get_cursor_current();
    let mut winding = false;
    let mut wounded = false;
    for tick in 1..=32 * 60 {
        w.resource_mut::<Time>()
            .advance_by(std::time::Duration::from_secs_f32(1. / 32.));
        w.resource_mut::<GameTickConfig>().tick = tick;
        w.run_schedule(FixedUpdate);
        if !wounded {
            let party = w.resource::<Party>();
            for reaction in reactions.read(w.resource::<Messages<Reaction>>()) {
                let i = reaction.member;
                if matches!(
                    reaction.kind,
                    crate::mm6::game::events::reactions::Kind::Animation(
                        openmm_data::assets::monsters::combat::DAMAGED
                    )
                ) && party.members[i].hp < starting_hp[i]
                {
                    assert!(winding, "guard damage without windup");
                    assert_eq!(
                        i32::from(party.members[i].hp),
                        w.resource::<ActiveSave>().party.characters[i].hp
                    );
                    wounded = true;
                }
            }
        }
        let eye = w.get::<Transform>(player).unwrap().translation;
        let mut target = None;
        for &id in &ids {
            let tf = *w.get::<Transform>(id).unwrap();
            *w.get_mut::<GlobalTransform>(id).unwrap() = tf.into();
            let a = w.get::<Actor>(id).unwrap();
            if a.hp <= 0 {
                continue;
            }
            winding |= a.winding.is_some();
            let d = eye.distance_squared(tf.translation);
            if target.is_none_or(|(best, _)| d < best) {
                target = Some((d, tf.translation));
            }
        }
        let mut moved = false;
        if let Some((distance, pos)) = target {
            w.get_mut::<Transform>(player).unwrap().look_at(pos, Vec3::Y);
            if wounded && distance > 180. * 180. {
                // Run after fleeing guards. Restore the walking controls
                // before following the next waypoint through the doorway.
                let walking = w.resource::<ButtonInput<KeyCode>>().clone();
                let running = w.resource::<WorldState>().player.is_running;
                let mut keys = w.resource_mut::<ButtonInput<KeyCode>>();
                if running {
                    keys.release(KeyCode::ShiftLeft);
                } else {
                    keys.press(KeyCode::ShiftLeft);
                }
                walker.advance(w);
                w.insert_resource(walking);
                moved = true;
            }
            // A fleeing goblin can stay beyond 180 units for the whole
            // chase. Keep attacking while moving when in ordinary reach.
            if wounded && distance <= 407. * 407. {
                w.write_message(attack);
            }
        } else if recovery(w)[active] == 0 {
            w.write_message(turns::Command::Select(active));
        }
        if !moved {
            w.run_system_once(crate::mm6::game::state::time::advance_game_time)
                .unwrap();
        }
        w.run_schedule(Update);
        w.run_schedule(PostUpdate);
        if ids.iter().all(|&id| w.get::<ActorDead>(id).is_some())
            && w.resource::<Party>().active == active
            && recovery(w)[active] == 0
        {
            assert!(wounded);
            assert!(
                w.resource::<Party>()
                    .members
                    .iter()
                    .zip(xp)
                    .any(|(m, old)| m.experience > old)
            );
            let nearest = ids
                .iter()
                .copied()
                .min_by(|&a, &b| {
                    let distance = |id| w.get::<Transform>(id).unwrap().translation.distance_squared(eye);
                    distance(a).total_cmp(&distance(b))
                })
                .unwrap();
            let at = w.get::<Transform>(nearest).unwrap().translation;
            assert!(eye.distance(at) < 512.);
            assert!(!w.resource_mut::<indoor::OccluderFaces>().blocked(eye, at));
            search(w, nearest);
            return;
        }
    }
    panic!(
        "Keypad guards survived. wound {wounded}, hp {:?}, party {:?}",
        health(w).values(),
        w.resource::<Party>().members.each_ref().map(|m| m.hp)
    );
}

/// Use the same search operation as a world click. A loot roll can leave the
/// body searchable. A removed body must already be absent before checkpointing.
pub(super) fn search(w: &mut World, corpse: Entity) {
    let origin = *w.get::<actors::Origin>(corpse).unwrap();
    let before = w.resource::<WorldState>().game_vars.gold;
    w.run_system_once(
        move |mut bodies: crate::mm6::game::actors::loot::Corpses,
              mut commands: Commands,
              assets: Res<GameAssets>,
              mut save: ResMut<ActiveSave>,
              mut world: ResMut<WorldState>,
              party: Res<Party>| {
            bodies
                .search(corpse, &mut commands, &assets, &mut save, &mut world, &party)
                .unwrap();
        },
    )
    .unwrap();
    let state = w.resource::<WorldState>();
    let save = w.resource::<ActiveSave>();
    assert!(state.game_vars.gold >= before);
    let removed = save
        .actors_on(&state.map.name)
        .and_then(|rows| rows.get(&origin))
        .is_some_and(|row| row.removed);
    assert_eq!(w.get::<Actor>(corpse).is_none(), removed);
}
