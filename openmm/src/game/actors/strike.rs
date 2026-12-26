//! Resolve a physical attack from the same party commands in live and paused combat.
use super::{Actor, KillActorEvent, damage::Enemy, target::HostileTarget};
use crate::game::events::reactions::{Kind, Reaction};
use crate::{
    assets::GameAssets,
    game::{
        player::{
            Player, PlayerSettings,
            party::{Party, creation::SplitMix64, turns::Command},
        },
        save::ActiveSave,
        sound::effects::PlayOnceSoundEvent,
        ui::{UiMode, UiState},
    },
    screens::runtime::ScreenLayers,
};
use bevy::prelude::*;
use openmm_data::assets::global_text::Label;
use openmm_data::assets::monsters::{
    combat::{attack_cue, attack_range},
    resist::Damage,
};
use openmm_data::{ActorSoundSlot, assets::portraits::Threat};

#[test]
fn attack_only_reaches_world_and_top_turn_layer() {
    assert!(available(UiMode::World, None));
    assert!(available(UiMode::TurnBattle, Some("turnbattle")));
    assert!(!available(UiMode::TurnBattle, Some("spellbook")));
    assert!(!available(UiMode::World, Some("chdetails")));
    assert!(!available(UiMode::Building, None));
}

fn available(mode: UiMode, modal: Option<&str>) -> bool {
    matches!(
        (mode, modal),
        (UiMode::World, None) | (UiMode::TurnBattle, Some("turnbattle"))
    )
}

pub(super) fn attack(
    mut commands: MessageReader<Command>,
    mut targets: ParamSet<(HostileTarget, Query<(&mut Actor, &GlobalTransform, Option<&Enemy>)>)>,
    player: Query<&Transform, With<Player>>,
    settings: Res<PlayerSettings>,
    party: Res<Party>,
    mut save: ResMut<ActiveSave>,
    assets: Res<GameAssets>,
    layers: Res<ScreenLayers>,
    mut ui: ResMut<UiState>,
    time: Res<Time>,
    mut kill: MessageWriter<KillActorEvent>,
    mut reactions: MessageWriter<Reaction>,
    mut sounds: Option<MessageWriter<PlayOnceSoundEvent>>,
    mut random: Local<Option<SplitMix64>>,
    controls: Option<Res<crate::game::controls::ControlSettings>>,
) {
    let Some(clicked) = commands
        .read()
        .filter_map(|command| match command {
            Command::Attack(target) => Some(*target),
            _ => None,
        })
        .last()
    else {
        return;
    };
    let i = party.active;
    if !available(ui.mode, layers.top_modal_id()) || !party.capable(i) || save.party.characters[i].recovery_delay > 0 {
        return;
    }
    let now = time.elapsed_secs_f64();
    let data = assets.data();
    let unavailable = data.text.get(Label::NoTarget).unwrap_or_default();
    let Some(target) = clicked.or_else(|| targets.p0().nearest()) else {
        ui.footer.set_status(unavailable, 2., now);
        return;
    };
    let mut actors = targets.p1();
    let Ok((mut actor, tf, enemy)) = actors.get_mut(target) else {
        return;
    };
    if !actor.hostile || actor.hp <= 0 {
        return;
    }
    let Ok(player) = player.single() else { return };
    let delta = actor.party_delta(tf.translation(), player.translation, settings.eye_height);
    let ranged = Threat::at(delta.abs().as_uvec3().to_array(), actor.collision_radius as u32) != Threat::Red;
    let (Some(db), Some(growth)) = (&data.items_table, &data.growth) else {
        return;
    };
    let rng = random.get_or_insert_with(SplitMix64::seeded);
    let Some((damage, delay)) = save.party.characters[i].strike(db, growth, ranged, || rng.next_u64()) else {
        ui.footer.set_status(unavailable, 2., now);
        return;
    };
    save.party.characters[i].recovery_delay = delay;
    let damage = if let Some(enemy) = enemy {
        let bonus = save.party.characters[i].attack_bonus(db, growth, ranged);
        if enemy
            .0
            .hit(bonus, attack_range(ranged, delta.length() as u32), 0, rng.next_u64())
        {
            enemy.0.resist(Damage::Physical, damage, || rng.next_u64())
        } else {
            0
        }
    } else {
        damage
    };
    actor.hp = actor.hp.saturating_sub(damage).max(0);
    if let Some(id) = attack_cue(ranged, damage, actor.hp == 0, actor.max_hp, rng.next_u64()) {
        reactions.write(Reaction {
            member: i,
            kind: Kind::Animation(id),
        });
    }
    if damage == 0 {
        return;
    }
    if actor.hp == 0 {
        kill.write(KillActorEvent(target));
    } else {
        let sound_id = actor.sound_ids[ActorSoundSlot::GotHit as usize];
        if sound_id != 0
            && let Some(sounds) = &mut sounds
        {
            sounds.write(PlayOnceSoundEvent {
                sound_id: sound_id.into(),
                position: tf.translation(),
            });
        }
    }
    if controls.is_some_and(|c| !c.show_damage) {
        return;
    }
    let label = if actor.hp == 0 {
        Label::KillingBlow
    } else if ranged {
        Label::BowHit
    } else {
        Label::MeleeHit
    };
    let text = data
        .text
        .get(label)
        .unwrap_or_default()
        .replacen("%s", &party.members[i].name, 1)
        .replacen("%s", &actor.name, 1)
        .replacen("%lu", &damage.to_string(), 1);
    ui.footer.set_status(&text, 2., now);
}

#[test]
#[ignore = "uses installed MM6 equipment, executable and new-game template"]
fn paused_physical_attack_respects_recovery_and_processes_lethal_hit() {
    use crate::{
        game::{
            actors::{
                ActorParams, MonsterAiType,
                combat::{DyingTimer, monster_die_system},
            },
            save::slots::new_game_template,
            sprites::AnimationState,
        },
        screens::{Screen, ScreenKind},
        system::config::GameConfig,
    };
    let mut save = ActiveSave::from_file(new_game_template()).unwrap();
    save.party.characters[0].recovery_delay = 0;
    let mut party = Party::default();
    party.members[0].hp = 10;
    let mut app = App::new();
    app.insert_resource(GameAssets::new(openmm_data::get_data_path().into()).unwrap())
        .insert_resource(party)
        .insert_resource(save)
        .insert_resource(GameConfig::default())
        .init_resource::<UiState>()
        .init_resource::<ScreenLayers>()
        .init_resource::<Time>()
        .init_resource::<PlayerSettings>()
        .add_message::<Command>()
        .add_message::<KillActorEvent>()
        .add_message::<Reaction>()
        .add_systems(Update, attack)
        .add_systems(PostUpdate, monster_die_system);
    let world = app.world_mut();
    let mut screen = Screen::new("turnbattle");
    screen.kind = ScreenKind::Modal;
    let mut layers = world.resource_mut::<ScreenLayers>();
    layers.screens.insert("turnbattle".into(), screen);
    layers.order.push("turnbattle".into());
    world.resource_mut::<UiState>().mode = UiMode::TurnBattle;
    world.spawn((Player, Transform::default()));
    let actor = Actor::new(ActorParams {
        name: "Test".into(),
        hp: 1000,
        move_speed: 0.,
        position: Vec3::ZERO,
        hostile: true,
        variant: 1,
        sound_ids: [0; 4],
        tether_distance: 0.,
        attack_range: 1.,
        ddm_id: -1,
        group_id: 0,
        aggro_range: 0.,
        recovery_secs: 0.,
        sprite_half_height: 80.,
        collision_radius: 30.,
        can_fly: false,
        ai_type: MonsterAiType::Normal,
    });
    let target = world
        .spawn((
            actor,
            Transform::default(),
            GlobalTransform::default(),
            AnimationState::Idle,
        ))
        .id();
    let attack = Command::Attack(Some(target));
    world.write_message(attack);
    app.update();
    let hp = app.world().get::<Actor>(target).unwrap().hp;
    assert!((1..1000).contains(&hp));
    assert!(app.world().resource::<ActiveSave>().party.characters[0].recovery_delay > 0);
    app.world_mut().write_message(attack);
    app.update();
    assert_eq!(app.world().get::<Actor>(target).unwrap().hp, hp);
    app.world_mut().resource_mut::<ActiveSave>().party.characters[0].recovery_delay = 0;
    app.world_mut().get_mut::<Actor>(target).unwrap().hp = 1;
    app.world_mut().write_message(attack);
    app.update();
    assert!(app.world().get::<DyingTimer>(target).is_some());

    // A spell and a weapon can both report a kill before the deferred
    // DyingTimer insertion. The shared death handler must pay XP only once.
    let world = app.world_mut();
    let profile = world
        .resource::<GameAssets>()
        .data()
        .monsters
        .get("Goblin", 1)
        .unwrap()
        .combat();
    world
        .entity_mut(target)
        .remove::<DyingTimer>()
        .insert((Enemy(profile), AnimationState::Idle));
    world.write_message(KillActorEvent(target));
    world.write_message(KillActorEvent(target));
    app.update();
    assert_eq!(app.world().resource::<Party>().members[0].experience, 14);
    assert_eq!(app.world().resource::<ActiveSave>().party.characters[0].experience, 14);
}
