//! Resolve a physical attack from the same party commands in live and paused combat.
#[cfg(test)]
use super::KillActorEvent;
use super::projectile::{self, Arrival, Payload};
use super::{
    Actor,
    damage::{CombatProfile, PartyHit},
    target::CombatTargets,
};
use crate::mm6::game::events::casting;
use crate::mm6::game::events::reactions::{Kind, Reaction};
use crate::mm6::{
    assets::GameAssets,
    game::{
        player::{
            Player, PlayerSettings,
            party::{Party, creation::SplitMix64, turns::Command},
        },
        save::ActiveSave,
        sound::effects::PlayUiSoundEvent,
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
    party: ResMut<'w, Party>,
    save: ResMut<'w, ActiveSave>,
    assets: Res<'w, GameAssets>,
    ui: ResMut<'w, UiState>,
    time: Res<'w, Time>,
    clock: Option<Res<'w, crate::mm6::game::state::GameTime>>,
    commands: Commands<'w, 's>,
    reactions: MessageWriter<'w, Reaction>,
    random: Local<'s, Option<SplitMix64>>,
    controls: Option<Res<'w, crate::mm6::game::controls::ControlSettings>>,
}

#[derive(Clone, Copy)]
pub(crate) struct Blow {
    member: usize,
    damage: WeaponDamage,
    kind: Damage,
    bonus: i32,
    origin: Vec3,
    ranged: bool,
    pub(super) range: u8,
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
    mut wands: Option<MessageWriter<casting::Command>>,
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
        save,
        assets,
        ui,
        clock,
        random,
        commands: spawn,
        reactions,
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
    if turn.blocked(ui.mode, party, save) {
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
    if let Some(id) = save.party.characters[i].wand_spell(db) {
        if let Some(writer) = wands.as_mut() {
            writer.write(casting::Command::Wand { caster: i, id, clicked });
        }
        return;
    }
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
    save.party.characters[i].recovery_delay = if ui.mode == UiMode::TurnBattle {
        recovery.max(30)
    } else {
        openmm_data::save::character::realtime_recovery(if fire { recovery } else { recovery.max(30) })
    };
    if let Some(output) = swings.as_mut() {
        output.write(PlayUiSoundEvent {
            sound_id: attacker.weapon_sound(db, fire),
        });
    }
    // 0x4047D7–0x404929 measures from the firing member at one third
    // of party height to three quarters of the target's height (0x4049AF).
    // An unaimed shot has no target distance. Use the ordinary ranged roll.
    let distance = victim.as_ref().map_or(1, |(_, (actor, tf, _))| {
        let offset = projectile::party_offset(forward, i);
        let source =
            player.translation + offset + Vec3::Y * (super::super::player::STANDING_HEIGHT / 3. - settings.eye_height);
        let target = tf.translation() + Vec3::Y * ((actor.sprite_half_height * 1.5).trunc() - actor.sprite_half_height);
        source.distance(target) as u32
    });
    let range = attack_range(fire, distance);
    // 0x421CC4 selects the main-hand modifier even for a wrapped zero.
    let bonus = attacker.attack_bonus(db, growth, skills, range != 0);

    let blow = Blow {
        kind: if blaster { Damage::Energy } else { Damage::Physical },
        member: i,
        damage,
        bonus,
        origin: from,
        ranged: fire,
        range,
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
            // 0x42A0FA reacts once to the bow command, including an untargeted volley.
            if !blaster {
                reactions.write(Reaction::animation(i, 50));
            }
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
    mut actors: Query<(Entity, &mut Actor, &GlobalTransform, Option<&CombatProfile>)>,
    mut cover: super::target::CombatCover,
    mut strikes: Strikes,
) {
    for shot in arrivals.read() {
        let Payload::Weapon(blow) = shot.payload else { continue };
        if blow.damage.explodes() {
            projectile::flash(&mut strikes.commands, 1051, shot.point, 0.);
            // 0x45cd5d: even a wall impact can hit nearby actors. A bow
            // explosion does not target party members.
            for (id, mut actor, tf, enemy) in &mut actors {
                let at = tf.translation();
                let sight = at.with_y(at.y - actor.sprite_half_height + 50.);
                if actor.hp <= 0
                    || strikes
                        .clock
                        .as_ref()
                        .is_some_and(|c| actor.effects.incapacitated(c.ticks()))
                    || at.distance_squared(shot.point) >= (512. + actor.collision_radius).powi(2)
                    || cover.blocked(sight, shot.point)
                {
                    continue;
                }
                strikes.resolve(id, &mut actor, tf, enemy, blow);
            }
        } else if let Some(id) = shot.target
            && let Ok((_, mut actor, tf, enemy)) = actors.get_mut(id)
        {
            strikes.resolve(id, &mut actor, tf, enemy, blow);
        }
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
            save,
            assets,
            ui,
            time,
            clock,
            reactions,
            random,
            controls,
            commands,
        } = self;
        if actor.hp <= 0 {
            return;
        }
        let Blow {
            kind,
            member: i,
            damage: weapon,
            bonus,
            origin,
            ranged,
            range,
        } = blow;
        let rng = random.get_or_insert_with(SplitMix64::seeded);
        let data = assets.data();
        let now = time.elapsed_secs_f64();
        let show_damage = controls.as_ref().is_none_or(|c| c.show_damage);
        let conditions = party.members[i].conditions;
        if openmm_data::save::character::SaveCharacter::curse_fails(conditions, || rng.next_u64()) {
            return;
        }
        let hit = enemy.is_none_or(|e| {
            let roll = rng.next_u64();
            if matches!(kind, Damage::Energy) {
                let skill = save.party.characters[i].skills[openmm_data::skills::Skill::Blaster as usize];
                e.0.blaster_hit(bonus, range, skill, roll)
            } else {
                e.0.hit(bonus, range, 0, roll)
            }
        });
        let (physical, extra) = if hit {
            let stone = clock.as_ref().is_some_and(|c| actor.effects.stoned(c.ticks()));
            weapon.on_hit(enemy.map(|e| e.0), kind, conditions, stone, || rng.next_u64())
        } else {
            (0, 0)
        };
        let damage = physical.saturating_add(extra);
        actor.take_party_hit(
            target,
            PartyHit::Weapon {
                ranged,
                physical,
                extra,
                overlays: weapon.overlays(),
            },
            enemy,
            commands,
        );
        if actor.hp > 0 && physical > 0 {
            let drain = weapon.drain(physical, actor.hp);
            if drain > 0 {
                casting::heal(&mut party.members[i], &mut save.party.characters[i], drain);
            }
            let (speed, delay) = weapon.impulse(physical, actor.max_hp, enemy.map(|e| e.0), || rng.next_u64());
            actor.attack_timer += f32::from(delay) / openmm_data::save::character::RECOVERY_PER_SECOND;
            if speed > 0 {
                let delta = tf.translation() - origin;
                let direction = if actor.can_fly { delta } else { delta.with_y(0.) };
                actor.knockback = direction.normalize_or_zero() * f32::from(speed);
            }
        }
        if let Some(id) = attack_cue(ranged, physical, actor.hp == 0, actor.max_hp, rng.next_u64()) {
            reactions.write(Reaction {
                member: i,
                kind: Kind::Animation(id),
            });
        }
        if damage == 0 || !show_damage {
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
#[ignore = "uses installed MM6 character growth and weapon delays"]
fn movement_preset_does_not_accelerate_real_time_melee() {
    use crate::system::config::{GameConfig, Profile};
    use openmm_data::save::character::{CHARACTER_SIZE, SaveCharacter};
    let mut w = super::encounter_tests::setup();
    w.init_resource::<crate::mm6::game::state::WorldState>();
    for (profile, speed) in [(Profile::Classic, 1.), (Profile::Modern, 1.25), (Profile::Modern, 8.)] {
        let mut cfg = w.resource_mut::<GameConfig>();
        cfg.apply_profile(profile);
        cfg.movement_speed = speed;
        let mut member = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
        member.base_stats.fill(13);
        w.resource_mut::<ActiveSave>().party.characters[0] = member;
        w.resource_mut::<Party>().active = 0;
        w.write_message(Command::Attack(None));
        w.run_schedule(Update);
        // Unarmed with neutral Speed costs 100 units, including a miss.
        assert_eq!(w.resource::<ActiveSave>().party.characters[0].recovery_delay, 213);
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
        .add_observer(super::splat::on_hit)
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
            origin: Vec3::ZERO,
            ranged: true,
            range: 1,
        }),
        target: Some(target),
        point: Vec3::ZERO,
    });
    app.update();
    let world = app.world_mut();
    assert_eq!(world.get::<Actor>(target).unwrap().hp, 996);
    let splats = |w: &World| {
        w.get::<Children>(target)
            .into_iter()
            .flatten()
            .filter(|child| w.get::<super::splat::Splat>(**child).is_some())
            .count()
    };
    assert_eq!(splats(world), 0, "plain arrow");
    world.resource_mut::<Party>().members[0].conditions = 0;
    world.get_mut::<Actor>(target).unwrap().hp = 1000;
    let attack = Command::Attack(Some(target));
    world.write_message(attack);
    app.update();
    let hp = app.world().get::<Actor>(target).unwrap().hp;
    assert!((1..1000).contains(&hp));
    assert_eq!(splats(app.world()), 1, "melee contact");
    let sounds = app.world().resource::<Messages<PlayUiSoundEvent>>();
    let mut heard = sounds.get_cursor();
    assert_eq!(heard.read(sounds).count(), 1);
    assert!(app.world().resource::<ActiveSave>().party.characters[0].recovery_delay > 0);
    app.world_mut().write_message(attack);
    app.update();
    assert_eq!(app.world().get::<Actor>(target).unwrap().hp, hp);
    assert_eq!(splats(app.world()), 1, "blocked by recovery");
    assert_eq!(
        heard.read(app.world().resource::<Messages<PlayUiSoundEvent>>()).count(),
        0
    );
    app.world_mut().resource_mut::<ActiveSave>().party.characters[0].recovery_delay = 0;
    app.world_mut().get_mut::<Actor>(target).unwrap().hp = 1;
    app.world_mut().write_message(attack);
    app.update();
    assert!(app.world().get::<DyingTimer>(target).is_some());
    assert_eq!(splats(app.world()), 2, "lethal contact");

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

#[cfg(test)]
pub(super) fn equipped(assets: &GameAssets, id: u16, special: u8) -> openmm_data::save::character::SaveCharacter {
    use openmm_data::save::character::{CHARACTER_SIZE, SaveCharacter};
    let mut member = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
    member.skills.fill(1);
    member.base_stats.fill(13);
    assert!(member.receive_item(assets.assets(), id));
    // The first generated item occupies record zero in this synthetic character.
    let mut bytes = member.to_bytes();
    bytes[0x144 + 12] = special;
    bytes[0x144 + 16] = 1;
    let mut member = SaveCharacter::parse(&bytes);
    member
        .equip(
            member.pack_item(0).unwrap(),
            assets.data().items_table.as_ref().unwrap(),
            None,
        )
        .unwrap();
    member
}

#[test]
#[ignore = "uses the installed spell and wand tables"]
fn a_charged_wand_uses_the_attack_command_and_no_spell_points() {
    use openmm_data::save::inventory::equipment::Slot;
    let mut app = casting::learned_spell(12, 301, 2, 0);
    app.init_resource::<PlayerSettings>()
        .add_message::<Command>()
        .add_systems(Update, attack.after(casting::handle));
    let w = app.world_mut();
    w.spawn((Player, Transform::default()));
    let caster = equipped(w.resource::<GameAssets>(), 154, 0);
    assert_eq!(
        caster.wand_spell(w.resource::<GameAssets>().data().items_table.as_ref().unwrap()),
        Some(90)
    );
    w.resource_mut::<ActiveSave>().party.characters[0] = caster;
    w.write_message(Command::Attack(None));
    app.update();
    app.update();
    let w = app.world_mut();
    let c = &w.resource::<ActiveSave>().party.characters[0];
    assert_eq!(c.sp, 0);
    assert!(c.recovery_delay > 0);
    assert_eq!(c.equipped(Slot::MainHand), None);
    assert_eq!(w.query::<&projectile::Flight>().iter(w).count(), 1);
}

#[test]
#[ignore = "uses installed actor and bow data"]
fn carnage_hits_visible_bystanders_without_harming_the_party() {
    use super::encounter_tests::{add, setup};
    use crate::mm6::game::map::indoor::{OccluderFaceInfo, OccluderFaces};
    use bevy::ecs::system::RunSystemOnce;
    let mut w = setup();
    w.init_resource::<Messages<Arrival>>();
    let game = w.resource::<GameAssets>();
    let archer = equipped(game, 42, 3);
    let data = game.data();
    let (damage, _) = archer
        .roll_attack(
            data.items_table.as_ref().unwrap(),
            data.growth.as_ref().unwrap(),
            default(),
            true,
            || 1,
        )
        .unwrap();
    let targets = [-200., 50., 200., 900.].map(|x| {
        let id = add(&mut w, "Goblin", x);
        w.entity_mut(id)
            .remove::<CombatProfile>()
            .insert(GlobalTransform::from_translation(Vec3::X * x));
        w.get_mut::<Actor>(id).unwrap().hp = 100;
        id
    });
    w.insert_resource(OccluderFaces::new(vec![OccluderFaceInfo {
        normal: Vec3::X,
        plane_dist: 100.,
        vertices: [(-500., -500.), (500., -500.), (500., 500.), (-500., 500.)]
            .map(|(y, z)| Vec3::new(100., y, z))
            .to_vec(),
    }]));
    w.write_message(Arrival {
        payload: Payload::Weapon(Blow {
            member: 0,
            damage,
            kind: Damage::Physical,
            bonus: 0,
            origin: Vec3::NEG_Z,
            ranged: true,
            range: 1,
        }),
        target: None,
        point: Vec3::ZERO,
    });
    w.run_system_once(landed).unwrap();
    assert_eq!(
        targets.map(|id| w.get::<Actor>(id).unwrap().hp < 100),
        [true, true, false, false]
    );
    assert!(w.resource::<Party>().members.iter().all(|m| m.hp == 1000));
}
