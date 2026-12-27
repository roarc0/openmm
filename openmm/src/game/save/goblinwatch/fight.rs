//! Exercise the HUD attack binding without supplying a target, damage or death.
use super::*;
use crate::{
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

pub(super) fn defeat_ambusher(w: &mut World) {
    let hud: Screen = ron::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/screens/playing.ron"
    )))
    .unwrap();
    let Action::Party(attack @ turns::Command::Attack(None)) = parse_action(&hud.keys["A"][0]) else {
        panic!("A must use the live aim path");
    };
    w.init_resource::<Round>();
    w.init_resource::<Messages<ScreenActions>>();
    w.resource_mut::<Schedules>().add_systems(Update, turns::update);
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
