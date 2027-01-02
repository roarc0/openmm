//! Resolve hits on actors and party members before dispatching feedback.
use super::projectile::{self, Arrival, Payload};
use crate::mm6::{
    assets::GameAssets,
    game::{
        events::reactions::{Kind, PortraitEffect, Reaction},
        optional::OptionalWrite,
        player::party::{Party, creation::SplitMix64, member::Skill},
        save::ActiveSave,
        state::GameTime,
    },
};
use bevy::{ecs::system::SystemParam, prelude::*};
use openmm_data::assets::monsters::combat::{Attack, Combat, DAMAGED, kill_shares, rewarded_experience};
use openmm_data::assets::{
    monsters::bonus::{BonusOutcome, Effect},
    portraits::Sparkle,
};

#[derive(Component)]
pub(crate) struct CombatProfile(pub Combat);

/// The same first hostile hit can come from melee, an arrow or a spell.
#[derive(Event)]
pub(super) struct Provoked;

pub(super) fn penalize_aggression(_: On<Provoked>, world: Option<ResMut<crate::mm6::game::state::WorldState>>) {
    if let Some(mut world) = world {
        world.game_vars.reputation = world.game_vars.reputation.saturating_sub(50);
    }
}

/// Damage has already been rolled against the actual victim. Keep each
/// elemental bonus separate from the part that can provoke and interrupt.
#[derive(Clone, Copy)]
pub(crate) enum PartyHit {
    Weapon {
        ranged: bool,
        physical: i16,
        extra: i16,
        overlays: [Option<i16>; 2],
    },
    SpellProjectile(i16),
    Direct(i16),
    Deflection,
}

#[derive(Event)]
pub(crate) struct ActorHit {
    pub victim: Entity,
    pub hit: PartyHit,
    pub flinched: bool,
}

impl super::Actor {
    pub(crate) fn take_party_hit(
        &mut self,
        victim: Entity,
        hit: PartyHit,
        profile: Option<&CombatProfile>,
        commands: &mut Commands,
    ) -> bool {
        if self.hp <= 0 {
            return false;
        }
        let (base, extra) = match hit {
            PartyHit::Weapon { physical, extra, .. } => (physical, extra),
            PartyHit::SpellProjectile(n) | PartyHit::Direct(n) => (n, 0),
            PartyHit::Deflection => (0, 0),
        };
        let deflected = matches!(hit, PartyHit::Deflection);
        // 0x430EB2 and 0x4314EC check flight even on a miss.
        if self.fleeing && !deflected {
            self.attributes |= openmm_data::assets::monsters::behavior::STAND_GROUND;
            self.fleeing = false;
        }
        let damage = base.saturating_add(extra);
        if damage <= 0 && !deflected {
            return false;
        }
        // VI 0x431287: elemental damage alone reduces health without a flinch.
        if base > 0 {
            self.effects.break_charm();
            if !self.hostile {
                commands.trigger(Provoked);
            }
            self.alert();
        }
        self.hp = self.hp.saturating_sub(damage).max(0);
        let flinched = (base > 0 || deflected) && self.flinch(victim, profile, commands);
        if flinched && !deflected {
            commands.trigger(super::aggression::Alert(victim));
        }
        if self.hp == 0 {
            commands.write_message(super::KillActorEvent(victim));
        }
        commands.trigger(ActorHit { victim, hit, flinched });
        flinched
    }

    fn flinch(&mut self, victim: Entity, profile: Option<&CombatProfile>, commands: &mut Commands) -> bool {
        // 0x4037BD protects attack actions and the current recoil.
        if self.hp == 0 || self.winding.is_some() || self.attack_anim_remaining > 0. || self.hit_remaining > 0. {
            return false;
        }
        // Recoil replaces the current movement action, including its
        // remaining duration. Weapon recovery runs independently.
        self.route.clear();
        self.decision_delay = 0.;
        if let Some(profile) = profile {
            self.hit_remaining =
                f32::from(profile.0.animation_ticks[3]) / openmm_data::save::character::RECOVERY_PER_SECOND;
            if self.hit_remaining > 0. {
                commands
                    .entity(victim)
                    .insert(crate::mm6::game::sprites::AnimationState::Hit);
            }
        }
        true
    }
}

#[test]
#[ignore = "uses the installed MM6 monster and equipment tables"]
fn damage_reaches_the_intended_face_and_xp_is_shared() {
    use crate::mm6::game::save::slots::new_game_template;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::from_file(new_game_template()).unwrap();
    let mut party = Party::default();
    for m in &mut party.members {
        m.hp = 50;
        m.skills.fill(0);
        m.conditions = 0;
        m.experience = 0;
    }
    let goblin = CombatProfile(assets.data().monsters.get("Goblin", 1).unwrap().combat());
    let result = wound(&mut party, &mut save, 2, 7, 10);
    assert_eq!(result.member, 2);
    assert!(matches!(result.kind, Kind::Animation(24)));
    assert_eq!(party.members[2].hp, 43);
    assert_eq!(save.party.characters[2].hp, 43);
    assert_eq!(party.members[1].hp, 50);
    reward(&goblin, &mut party, &mut save);
    assert_eq!(party.members[2].experience, 14);
    assert_eq!(save.party.characters[2].experience, 14);
}

pub(super) fn reward(enemy: &CombatProfile, party: &mut Party, save: &mut ActiveSave) {
    let shares = kill_shares(
        enemy.0.experience,
        party.members.each_ref().map(|m| m.conditions),
        party.members.each_ref().map(|m| m.skills[Skill::Learning as usize]),
        save.party.experience_bonus(&save.npcs),
    );
    for (i, gain) in shares.into_iter().enumerate() {
        if gain > 0 {
            let member = &mut party.members[i];
            member.experience = rewarded_experience(member.experience, gain);
            save.party.characters[i].experience = member.experience;
        }
    }
}

pub(crate) fn wound(party: &mut Party, save: &mut ActiveSave, i: usize, amount: i16, ticks: u64) -> Reaction {
    let member = &mut party.members[i];
    let c = &mut save.party.characters[i];
    c.hp = i32::from(member.hp);
    c.wound_at_tick(amount, &mut member.conditions, ticks);
    member.hp = c.hp.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
    Reaction {
        member: i,
        kind: Kind::Animation(DAMAGED),
    }
}

#[derive(SystemParam)]
pub(super) struct Incoming<'w, 's> {
    commands: Commands<'w, 's>,
    party: ResMut<'w, Party>,
    save: ResMut<'w, ActiveSave>,
    assets: Res<'w, GameAssets>,
    clock: Res<'w, GameTime>,
    portraits: Option<MessageWriter<'w, PortraitEffect>>,
    reactions: MessageWriter<'w, Reaction>,
    sounds: MessageWriter<'w, crate::mm6::game::sound::effects::PlayUiSoundEvent>,
    map: Option<Res<'w, crate::mm6::game::map::CurrentMap>>,
    world: Option<ResMut<'w, crate::mm6::game::state::WorldState>>,
    cover: super::target::CombatCover<'w>,
    random: Local<'s, Option<SplitMix64>>,
    audio_random: Local<'s, Option<SplitMix64>>,
    ui: Res<'w, crate::mm6::game::ui::UiState>,
}

pub(super) fn landed(mut arrivals: MessageReader<Arrival>, mut incoming: Incoming) {
    for shot in arrivals.read() {
        if let Payload::Monster(m, divisor) = shot.payload {
            incoming.hit(Attack::Projectile(m), divisor, None);
        }
    }
}
impl Incoming<'_, '_> {
    pub fn begin(
        &mut self,
        enemy: &CombatProfile,
        actor: &mut super::Actor,
        from: Vec3,
        to: Vec3,
        melee: bool,
    ) -> Option<openmm_data::assets::monsters::combat::Choice> {
        let rng = self.random.get_or_insert_with(SplitMix64::seeded);
        let choice = enemy
            .0
            .choose(!actor.effects.feebleminded(self.clock.ticks()), || rng.next_u64());
        if !melee && matches!(enemy.0.weapon(choice), Some(Attack::Melee(_))) {
            return None;
        }
        if self.cover.blocked(from, to) {
            actor.sight_blocked = true;
            return None;
        }
        actor.sight_blocked = false;
        Some(choice)
    }
    pub fn release(
        &mut self,
        enemy: &CombatProfile,
        actor: &super::Actor,
        from: Vec3,
        to: Vec3,
        eye_height: f32,
        choice: openmm_data::assets::monsters::combat::Choice,
    ) -> bool {
        if self.cover.blocked(from, to) {
            return false;
        }
        let rng = self.random.get_or_insert_with(SplitMix64::seeded);
        if choice == openmm_data::assets::monsters::combat::Choice::Spell {
            let Some(spell) = enemy.0.spell else {
                return false;
            };
            if actor.effects.feebleminded(self.clock.ticks()) {
                return false;
            }
            use openmm_data::assets::{monsters::casting::Delivery, spells::trap::Bolt};
            let data = self.assets.data();
            let now = self.clock.total_minutes();
            match spell.delivery() {
                Delivery::Dispel => self
                    .save
                    .party
                    .monster_dispel(now, data.growth.as_ref(), || rng.next_u64()),
                Delivery::Curse => {
                    for (i, m) in self.party.members.iter_mut().enumerate() {
                        if openmm_data::save::character::can_act(m.conditions) {
                            m.conditions |= 1;
                            self.save.party.characters[i].sync_conditions(m.conditions, now);
                        }
                    }
                }
                delivery => {
                    let Some(object) = data.projectiles.spell(spell.id) else {
                        return false;
                    };
                    let bolt = Bolt::from_monster(spell, enemy.0.preference);
                    if matches!(delivery, Delivery::Meteor) {
                        if self.map.as_ref().is_some_and(|m| m.0.is_indoor()) {
                            return false;
                        }
                        for i in 0..bolt.shots() {
                            let offset = if i == 0 {
                                Vec3::ZERO
                            } else {
                                Vec3::new(rng.index(1000) as f32 - 500., 0., rng.index(1000) as f32 - 500.)
                            };
                            let start = to + offset + Vec3::Y * 2500.;
                            projectile::launch(
                                &mut self.commands,
                                data,
                                object,
                                start,
                                to + offset,
                                Payload::Trap(bolt),
                            );
                        }
                    } else {
                        projectile::launch(&mut self.commands, data, object, from, to, Payload::Trap(bolt));
                    }
                }
            }
            return true;
        }
        let divisor = actor.effects.shrink(self.clock.ticks());
        let Some(attack) = enemy.0.weapon(choice) else {
            return false;
        };
        let attack = if matches!(attack, Attack::Melee(_)) {
            if !queued_melee_reaches(from, to - Vec3::Y * eye_height) {
                return false;
            }
            let can_cast = !actor.effects.feebleminded(self.clock.ticks());
            let Some(impact) = enemy.0.melee_impact(can_cast, || rng.next_u64()) else {
                return false;
            };
            impact
        } else {
            attack
        };
        if actor.effects.cursed(self.clock.ticks()) && attack.checks_armor() && rng.next_u64() % 100 < 50 {
            return true;
        }
        if let Attack::Projectile(missile) = attack {
            projectile::launch(
                &mut self.commands,
                self.assets.data(),
                missile.id,
                from,
                to,
                Payload::Monster(missile, divisor),
            );
        } else {
            self.hit(attack, divisor, Some(enemy.0));
        }
        true
    }
    fn hit(&mut self, source: Attack, divisor: i16, melee: Option<Combat>) {
        let data = self.assets.data();
        let (Some(db), Some(growth)) = (&data.items_table, &data.growth) else {
            return;
        };
        let rng = self.random.get_or_insert_with(SplitMix64::seeded);
        let preference = match source {
            Attack::Projectile(m) => m.preference,
            Attack::Melee(_) => melee.map(|m| m.preference).unwrap_or_default(),
        };
        let members = std::array::from_fn(|i| {
            let c = &self.save.party.characters[i];
            (c.class, c.sex, self.party.members[i].conditions)
        });
        let Some(i) = preference.target(members, rng.next_u64()) else {
            return;
        };
        let now = self.clock.total_minutes();
        let c = self.save.party.protected(i, now);
        let skills = self.save.party.combat_skills(&self.save.npcs);
        let armor = c.armor_class(db, growth, skills);
        if let Some(impact) = source.impact(&c, armor, growth, now, divisor, || rng.next_u64()) {
            let amount = impact.loss;
            if melee.is_some() {
                let roll = self.audio_random.get_or_insert_with(SplitMix64::seeded).next_u64();
                self.sounds.write(crate::mm6::game::sound::effects::PlayUiSoundEvent {
                    sound_id: c.melee_impact_sound(db, roll),
                });
            }
            let reaction = wound(&mut self.party, &mut self.save, i, amount, self.clock.ticks());
            if amount > 0 {
                self.reactions.write(reaction);
            }
            let effects = match source {
                Attack::Projectile(m) => m.effects,
                Attack::Melee(_) => melee.map(|m| m.effects).unwrap_or_default(),
            };
            if let Some(attack) = effects.gear_attack
                && let Some(result) =
                    attack.apply(&mut self.save.party.characters[i], &c, db, growth, || rng.next_u64())
            {
                if let openmm_data::save::inventory::equipment::gear_attack::GearResult::Stolen(id) = result
                    && let Some(world) = self.world.as_mut()
                {
                    world.game_vars.remove_item(id.into(), 1);
                }
                self.portraits.try_write(PortraitEffect {
                    member: i,
                    sparkle: Sparkle::Equipment,
                });
                let (animation, sound_id) = result.feedback();
                self.reactions.write(Reaction {
                    member: i,
                    kind: Kind::Animation(animation),
                });
                self.sounds
                    .write(crate::mm6::game::sound::effects::PlayUiSoundEvent { sound_id });
            }
            if let Some(effect) = effects.roll_bonus(
                &c,
                growth,
                |id| self.save.party.has_profession(&self.save.npcs, id),
                || rng.next_u64(),
            ) {
                let member = &mut self.party.members[i];
                let saved = &mut self.save.party.characters[i];
                saved.sp = i32::from(member.sp);
                let outcome = saved.apply_monster_bonus_at_tick(effect, &mut member.conditions, self.clock.ticks());
                if outcome != BonusOutcome::Blocked {
                    self.portraits.try_write(PortraitEffect {
                        member: i,
                        sparkle: effect.overlay(),
                    });
                    member.hp = saved.hp.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
                    member.sp = saved.sp as i16;
                    let (animation, sound_id) = effect.feedback();
                    if outcome == BonusOutcome::Applied
                        && let Some(id) = animation
                    {
                        self.reactions.write(Reaction {
                            member: i,
                            kind: Kind::Animation(id),
                        });
                    }
                    self.sounds
                        .write(crate::mm6::game::sound::effects::PlayUiSoundEvent { sound_id });
                } else if effect == Effect::Stone {
                    self.portraits.try_write(PortraitEffect {
                        member: i,
                        sparkle: Sparkle::Vital,
                    });
                }
            }
            if self.ui.mode != crate::mm6::game::ui::UiMode::TurnBattle {
                self.save.party.characters[i].recover_from_hit(growth, now);
            }
            // VI 0x431E2C checks the victim after the monster bonus, even on repeated hits.
            if melee.is_some()
                && impact.before_resistance != 0
                && let Some(warning) = low_health_reaction(i, self.party.members[i].hp)
            {
                self.reactions.write(warning);
            }
            // 0x431F38 skips 0x4321DA on an armor miss.
            if let Attack::Projectile(m) = source
                && let Some(sound_id) = data.projectiles.get(m.id).and_then(|obj| obj.impact_sound())
            {
                self.sounds
                    .write(crate::mm6::game::sound::effects::PlayUiSoundEvent { sound_id });
            }
            // Account for both broken enchantments and a new condition.
            self.party.members[i].refresh_maxima(Some(growth), &self.save.party.characters[i], now);
        }
    }
}

fn low_health_reaction(member: usize, hp: i16) -> Option<Reaction> {
    (1..=5).contains(&hp).then_some(Reaction {
        member,
        kind: Kind::Animation(48),
    })
}

#[test]
fn low_health_warning_only_for_conscious_hp_range() {
    for hp in [-1, 0, 6] {
        assert!(low_health_reaction(2, hp).is_none());
    }
    for hp in 1..=5 {
        assert!(matches!(
            low_health_reaction(2, hp),
            Some(Reaction {
                member: 2,
                kind: Kind::Animation(48)
            })
        ));
    }
}

// The short melee reach applies at initiation. MM6 queues a 0x1400
// radius at 0x402008 and adds 32 at 0x430BBE before checking cover.
fn queued_melee_reaches(from: Vec3, feet: Vec3) -> bool {
    // 0x430B91–0x430BAC uses the impact elevation in the shift
    // count. x86 masks the count to five bits, as wrapping_shr does.
    let top = feet.y as i32 + super::super::player::STANDING_HEIGHT as i32;
    let vertical = top.wrapping_shr(1_u32.wrapping_sub(from.y as i32 as u32));
    let dx = from.x as i64 - feet.x as i64;
    let dz = from.z as i64 - feet.z as i64;
    dx * dx + dz * dz + i64::from(vertical).pow(2) < (5120_i64 + 32).pow(2)
}

#[test]
fn queued_melee_range_is_independent_of_swing_initiation() {
    assert!(queued_melee_reaches(Vec3::ZERO, Vec3::X * 650.));
    assert!(queued_melee_reaches(Vec3::ZERO, Vec3::X * 5151.));
    assert!(!queued_melee_reaches(Vec3::ZERO, Vec3::X * 5152.));
    assert!(queued_melee_reaches(Vec3::Y * 6016., Vec3::ZERO));
    assert!(!queued_melee_reaches(Vec3::Y * 6017., Vec3::Y * 6017.));
}

#[test]
#[ignore = "uses installed MM6 monster and attribute tables"]
fn resisted_cobra_hits_apply_poison_once_but_repeat_the_flash_and_sound() {
    use crate::mm6::game::sound::effects::PlayUiSoundEvent;
    use bevy::ecs::system::RunSystemOnce;
    let mut w = super::encounter_tests::setup();
    w.init_resource::<Messages<PortraitEffect>>();
    let mut cobra = w
        .resource::<GameAssets>()
        .data()
        .monsters
        .get("Cobra", 1)
        .unwrap()
        .clone();
    cobra.bonus_type = "Poison1x100".into();
    cobra.level = 100;
    use openmm_data::save::character::{CHARACTER_SIZE, SaveCharacter};
    let mut victim = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
    victim.base_stats.fill(13);
    w.resource_mut::<ActiveSave>().party.characters[2] = victim;
    let enemy = cobra.combat();
    let strike = enemy.attack(0).unwrap();
    for i in [0, 1, 3] {
        w.resource_mut::<Party>().members[i].conditions = 1 << 14;
    }
    w.resource_mut::<Party>().members[2].conditions = 1 << 2;
    w.resource_mut::<Party>().members[2].hp = 5;
    w.run_system_once(move |mut incoming: Incoming| {
        for _ in 0..2 {
            *incoming.random = Some(SplitMix64::from_seed(13));
            incoming.hit(strike, 100, Some(enemy));
        }
    })
    .unwrap();
    let member = &w.resource::<Party>().members[2];
    assert_eq!((member.hp, member.conditions), (5, 1 << 6));
    assert_eq!(w.resource::<ActiveSave>().party.characters[2].condition_mask(), 1 << 6);
    let reactions: Vec<_> = w.resource_mut::<Messages<Reaction>>().drain().collect();
    assert_eq!(reactions.len(), 1);
    assert_eq!(reactions[0].member, 2);
    assert!(matches!(reactions[0].kind, Kind::Animation(27)));
    let effects: Vec<_> = w.resource_mut::<Messages<PortraitEffect>>().drain().collect();
    assert_eq!(effects.len(), 2);
    assert!(effects.iter().all(|e| e.member == 2 && e.sparkle == Sparkle::Illness));
    let sounds: Vec<_> = w
        .resource_mut::<Messages<PlayUiSoundEvent>>()
        .drain()
        .map(|e| e.sound_id)
        .collect();
    for pair in sounds.chunks_exact(2) {
        assert!(matches!(pair[0], 108..=110 | 44));
        assert_eq!(pair[1], 222);
    }
    assert_eq!(sounds.len(), 4);
    assert_eq!(w.resource::<ActiveSave>().party.characters[2].recovery_delay, 46);
}

#[test]
#[ignore = "installed MM6 monster and equipment tables"]
fn primary_missile_breaks_gear_and_reacts_only_once() {
    use super::encounter_tests::setup;
    use crate::mm6::game::sound::effects::PlayUiSoundEvent;
    use bevy::ecs::system::RunSystemOnce;
    use openmm_data::assets::monsters::combat::Choice;
    let mut w = setup();
    w.init_resource::<Messages<PortraitEffect>>();
    w.init_resource::<Messages<Arrival>>();
    let mut stats = w
        .resource::<GameAssets>()
        .data()
        .monsters
        .get("Archer", 1)
        .unwrap()
        .clone();
    stats.bonus_type = "BrkArmor x100".into();
    stats.level = 100;
    stats.atk1_missile = "Fire".into();
    stats.atk2_missile = "Fire".into();
    stats.atk2_type = stats.atk1_type.clone();
    stats.atk2_damage = stats.atk1_damage.clone();
    let enemy = stats.combat();
    for i in [0, 1, 3] {
        w.resource_mut::<Party>().members[i].conditions = 1 << 14;
    }
    use crate::mm6::game::ui::{UiMode, UiState};
    use openmm_data::save::inventory::equipment::{Location, Slot};
    w.resource_mut::<UiState>().mode = UiMode::TurnBattle;
    let victim = super::strike::equipped(w.resource(), 66, 0);
    w.resource_mut::<ActiveSave>().party.characters[2] = victim;
    for (choice, breaks) in [
        (Choice::Secondary, false),
        (Choice::Primary, true),
        (Choice::Primary, false),
    ] {
        let Attack::Projectile(m) = enemy.weapon(choice).unwrap() else {
            panic!()
        };
        w.write_message(Arrival {
            payload: Payload::Monster(m, 100),
            target: None,
            point: Vec3::ZERO,
        });
        w.run_system_once(|reader: MessageReader<Arrival>, mut incoming: Incoming| {
            *incoming.random = Some(SplitMix64::from_seed(13));
            landed(reader, incoming);
        })
        .unwrap();
        w.resource_mut::<Messages<Arrival>>().clear();
        let victim = &w.resource::<ActiveSave>().party.characters[2];
        assert_eq!(victim.recovery_delay, 0);
        let armor = victim.inspect_item(Location::Worn(Slot::Armor)).unwrap();
        assert_eq!(armor.broken(), choice == Choice::Primary);
        let sounds: Vec<_> = w
            .resource_mut::<Messages<PlayUiSoundEvent>>()
            .drain()
            .map(|e| e.sound_id)
            .collect();
        let cues: Vec<_> = w.resource_mut::<Messages<Reaction>>().drain().collect();
        let flashes: Vec<_> = w.resource_mut::<Messages<PortraitEffect>>().drain().collect();
        if breaks {
            assert_eq!(sounds, [47]);
            assert!(matches!(
                cues.as_slice(),
                [Reaction {
                    member: 2,
                    kind: Kind::Animation(40)
                }]
            ));
            assert!(matches!(
                flashes.as_slice(),
                [PortraitEffect {
                    member: 2,
                    sparkle: Sparkle::Equipment
                }]
            ));
        } else {
            assert!(sounds.is_empty() && cues.is_empty() && flashes.is_empty());
        }
    }
}
