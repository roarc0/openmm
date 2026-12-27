//! Resolve a physical attack from the same party commands in live and paused combat.
use super::projectile::{self, Arrival, Payload};
use super::{Actor, KillActorEvent, damage::CombatProfile, target::CombatTargets};
use crate::mm6::game::events::reactions::{Kind, Reaction};
use crate::mm6::{
    assets::GameAssets,
    game::{
        player::{
            Player, PlayerSettings,
            party::{Party, creation::SplitMix64, turns::Command},
        },
        save::ActiveSave,
        sound::effects::{PlayOnceSoundEvent, PlayUiSoundEvent},
        ui::{UiMode, UiState},
    },
    screens::runtime::ScreenLayers,
};
use bevy::prelude::*;
use openmm_data::ActorSoundSlot;
use openmm_data::assets::global_text::Label;
use openmm_data::assets::monsters::{
    combat::{attack_cue, attack_range},
    resist::Damage,
};
use openmm_data::save::inventory::equipment::WeaponDamage;

#[test]
fn attack_only_reaches_world_and_top_turn_layer() {
    assert!(available(UiMode::World, None));
    assert!(available(UiMode::TurnBattle, Some("turnbattle")));
    assert!(!available(UiMode::TurnBattle, Some("spellbook")));
    assert!(!available(UiMode::World, Some("chdetails")));
    assert!(!available(UiMode::Building, None));
}

pub(crate) fn available(mode: UiMode, modal: Option<&str>) -> bool {
    matches!(
        (mode, modal),
        (UiMode::World, None) | (UiMode::TurnBattle, Some("turnbattle"))
    )
}

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Strikes<'w, 's> {
    party: Res<'w, Party>,
    assets: Res<'w, GameAssets>,
    ui: ResMut<'w, UiState>,
    time: Res<'w, Time>,
    clock: Option<Res<'w, crate::mm6::game::state::GameTime>>,
    commands: Commands<'w, 's>,
    kill: MessageWriter<'w, KillActorEvent>,
    reactions: MessageWriter<'w, Reaction>,
    sounds: Option<MessageWriter<'w, PlayOnceSoundEvent>>,
    random: Local<'s, Option<SplitMix64>>,
    controls: Option<Res<'w, crate::mm6::game::controls::ControlSettings>>,
}

#[derive(Clone, Copy)]
pub(crate) struct Blow {
    member: usize,
    damage: WeaponDamage,
    kind: Damage,
    bonus: i32,
    origin: Option<Vec3>,
}

type Victims<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Actor,
        &'static GlobalTransform,
        Option<&'static CombatProfile>,
    ),
>;

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct AttackInput<'w, 's> {
    commands: MessageReader<'w, 's, Command>,
    turn: crate::mm6::game::player::party::turns::TurnInput<'w, 's>,
    player: Query<'w, 's, &'static Transform, With<Player>>,
    settings: Res<'w, PlayerSettings>,
    layers: Res<'w, ScreenLayers>,
}

pub(super) fn attack(
    input: AttackInput,
    mut swings: Option<MessageWriter<PlayUiSoundEvent>>,
    mut targets: ParamSet<(CombatTargets, Victims)>,
    mut save: ResMut<ActiveSave>,
    mut strikes: Strikes,
) {
    let AttackInput {
        mut commands,
        turn,
        player,
        settings,
        layers,
    } = input;
    let Strikes {
        party,
        assets,
        ui,
        clock,
        random,
        commands: spawn,
        ..
    } = &mut strikes;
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
    if turn.blocked(ui.mode, party, &save) {
        return;
    }
    let i = party.active;
    if !available(ui.mode, layers.top_modal_id()) || !party.capable(i) || save.party.characters[i].recovery_delay > 0 {
        return;
    }
    let data = assets.data();
    let Ok(player) = player.single() else { return };
    let (target, forward) = targets.p0().aim(clicked, player);
    let mut actors = targets.p1();
    let victim = target.and_then(|id| actors.get_mut(id).ok().map(|row| (id, row)));
    let from = player.translation - Vec3::Y * settings.eye_height * 0.2;
    let mut point = None;
    let mut ranged = true;
    if let Some((_, (actor, tf, _))) = &victim {
        point = Some(tf.translation());
        ranged = !actor.in_party_melee_reach(tf.translation(), player.translation, settings.eye_height);
    }
    let (Some(db), Some(growth)) = (&data.items_table, &data.growth) else {
        return;
    };
    let rng = random.get_or_insert_with(SplitMix64::seeded);
    let minutes = clock.as_ref().map_or_else(
        || save.party.ticks() / openmm_data::utils::time::TICKS_PER_MINUTE,
        |t| t.total_minutes(),
    );
    let skills = save.party.combat_skills(&save.npcs);
    let attacker = save.party.characters[i].empowered(minutes);
    // MM6.exe 0x42a32c fires a bow without a selected actor. With no
    // functional bow, the same input swings into empty space.
    let mut roll = || rng.next_u64();
    let blaster = attacker.has_blaster();
    let shot = if ranged || blaster {
        attacker.roll_attack(db, growth, skills, true, &mut roll)
    } else {
        None
    };
    let fire = shot.is_some();
    let Some((damage, delay)) = shot.or_else(|| attacker.roll_attack(db, growth, skills, false, roll)) else {
        return;
    };
    let recovery = attacker.attack_recovery(delay, minutes);
    save.party.characters[i].recovery_delay = if fire && ui.mode != UiMode::TurnBattle {
        recovery
    } else {
        recovery.max(30)
    };
    if let Some(output) = swings.as_mut() {
        output.write(PlayUiSoundEvent {
            sound_id: attacker.weapon_sound(db, fire),
        });
    }
    let bonus = attacker.attack_bonus(db, growth, skills, fire);

    let blow = Blow {
        kind: if blaster { Damage::Energy } else { Damage::Physical },
        member: i,
        damage,
        bonus,
        origin: fire.then_some(from),
    };
    if fire {
        let missile = if blaster {
            data.projectiles.blaster()
        } else {
            data.projectiles.arrow()
        };
        if let Some(id) = missile {
            let aim = point.unwrap_or_else(|| {
                let distance = data
                    .projectiles
                    .get(id)
                    .map_or(0., |obj| f32::from(obj.speed) * obj.seconds());
                from + forward * distance
            });
            projectile::launch_party(spawn, data, id, from, aim, Payload::Weapon(blow), i);
            // 0x422ca6 sets the volley size before charging recovery once.
            if !blaster
                && attacker.skills[openmm_data::skills::Skill::Bow as usize] & 0x80 != 0
                && let Some((damage, _)) = attacker.roll_attack(db, growth, skills, true, || rng.next_u64())
            {
                projectile::launch_party(spawn, data, id, from, aim, Payload::Weapon(Blow { damage, ..blow }), i);
            }
        }
    } else if !ranged && let Some((target, (mut actor, tf, enemy))) = victim {
        strikes.resolve(target, &mut actor, tf, enemy, blow);
    }
}

pub(super) fn landed(
    mut arrivals: MessageReader<Arrival>,
    mut actors: Query<(&mut Actor, &GlobalTransform, Option<&CombatProfile>)>,
    mut strikes: Strikes,
) {
    for shot in arrivals.read() {
        let Payload::Weapon(blow) = shot.payload else { continue };
        let Some(id) = shot.target else { continue };
        let Ok((mut actor, tf, enemy)) = actors.get_mut(id) else {
            continue;
        };
        strikes.resolve(id, &mut actor, tf, enemy, blow);
    }
}

impl Strikes<'_, '_> {
    fn resolve(
        &mut self,
        target: Entity,
        actor: &mut Actor,
        tf: &GlobalTransform,
        enemy: Option<&CombatProfile>,
        blow: Blow,
    ) {
        let Self {
            party,
            assets,
            ui,
            time,
            clock,
            kill,
            reactions,
            sounds,
            random,
            controls,
            commands,
        } = self;
        if actor.hp <= 0 || clock.as_ref().is_some_and(|c| actor.effects.stoned(c.ticks())) {
            return;
        }
        let Blow {
            kind,
            member: i,
            damage,
            bonus,
            origin,
        } = blow;
        let range = origin.map_or(0, |start| attack_range(true, start.distance(tf.translation()) as u32));
        let rng = random.get_or_insert_with(SplitMix64::seeded);
        let data = assets.data();
        let now = time.elapsed_secs_f64();
        let show_damage = controls.as_ref().is_none_or(|c| c.show_damage);
        let ranged = range != 0;
        let damage = damage.against(enemy.map_or(0, |profile| profile.0.monster_id));
        let damage = openmm_data::save::rest::fatigue::outgoing_damage(party.members[i].conditions, damage);
        let damage = if let Some(enemy) = enemy {
            if enemy.0.hit(bonus, range, 0, rng.next_u64()) {
                enemy.0.resist(kind, damage, || rng.next_u64())
            } else {
                0
            }
        } else {
            damage
        };
        let reacted = actor.take_party_hit(target, damage, enemy, commands);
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
        } else if reacted {
            let sound_id = actor.sound_ids[ActorSoundSlot::GotHit as usize];
            if sound_id != 0
                && let Some(sounds) = sounds
            {
                sounds.write(PlayOnceSoundEvent {
                    actor: Some(target),
                    sound_id: sound_id.into(),
                    position: tf.translation(),
                });
            }
        }
        if !show_damage {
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
}

#[test]
#[ignore = "uses installed MM6 equipment, executable and new-game template"]
fn paused_physical_attack_respects_recovery_and_processes_lethal_hit() {
    use crate::mm6::{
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
        .add_message::<PlayUiSoundEvent>()
        .add_message::<KillActorEvent>()
        .add_message::<Reaction>()
        .add_message::<Arrival>()
        .add_systems(Update, (attack, landed))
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
    // Weakness halves the rolled damage at impact, rounding odd values down.
    world.resource_mut::<Party>().members[0].conditions = 1 << 1;
    world.write_message(Arrival {
        payload: Payload::Weapon(Blow {
            member: 0,
            damage: 9.into(),
            kind: Damage::Physical,
            bonus: 0,
            origin: Some(Vec3::ZERO),
        }),
        target: Some(target),
        point: Vec3::ZERO,
    });
    app.update();
    let world = app.world_mut();
    assert_eq!(world.get::<Actor>(target).unwrap().hp, 996);
    world.resource_mut::<Party>().members[0].conditions = 0;
    world.get_mut::<Actor>(target).unwrap().hp = 1000;
    let attack = Command::Attack(Some(target));
    world.write_message(attack);
    app.update();
    let hp = app.world().get::<Actor>(target).unwrap().hp;
    assert!((1..1000).contains(&hp));
    let sounds = app.world().resource::<Messages<PlayUiSoundEvent>>();
    let mut heard = sounds.get_cursor();
    assert_eq!(heard.read(sounds).count(), 1);
    assert!(app.world().resource::<ActiveSave>().party.characters[0].recovery_delay > 0);
    app.world_mut().write_message(attack);
    app.update();
    assert_eq!(app.world().get::<Actor>(target).unwrap().hp, hp);
    assert_eq!(
        heard.read(app.world().resource::<Messages<PlayUiSoundEvent>>()).count(),
        0
    );
    app.world_mut().resource_mut::<ActiveSave>().party.characters[0].recovery_delay = 0;
    app.world_mut().get_mut::<Actor>(target).unwrap().hp = 1;
    app.world_mut().write_message(attack);
    app.update();
    assert!(app.world().get::<DyingTimer>(target).is_some());

    // A spell and a weapon can both report a kill before the deferred
    // DyingTimer insertion. The shared death handler must pay XP only once.
    let world = app.world_mut();
    use crate::mm6::game::state::WorldState;
    let mut state = WorldState::default();
    state.game_vars.actor_groups.insert(12, 7);
    world.insert_resource(state);
    world.get_mut::<Actor>(target).unwrap().ddm_id = 12;
    let profile = world
        .resource::<GameAssets>()
        .data()
        .monsters
        .get("Goblin", 1)
        .unwrap()
        .combat();
    world
        .entity_mut(target)
        .remove::<(DyingTimer, super::combat::Credited)>()
        .insert((CombatProfile(profile), AnimationState::Idle));
    world.write_message(KillActorEvent(target));
    world.write_message(KillActorEvent(target));
    app.update();
    assert_eq!(app.world().resource::<Party>().members[0].experience, 14);
    assert_eq!(app.world().resource::<ActiveSave>().party.characters[0].experience, 14);
    let state = app.world().resource::<WorldState>();
    assert_eq!(state.game_vars.killed_groups[&7], 1);
    assert!(state.game_vars.dead_actor_ids[&state.map.name.to_string()].contains(&12));
    let world = app.world_mut();
    world
        .entity_mut(target)
        .remove::<DyingTimer>()
        .insert(AnimationState::Idle);

    world.write_message(KillActorEvent(target));
    app.update();
    assert_eq!(app.world().resource::<WorldState>().game_vars.killed_groups[&7], 1);
    assert_eq!(app.world().resource::<Party>().members[0].experience, 14);
}
