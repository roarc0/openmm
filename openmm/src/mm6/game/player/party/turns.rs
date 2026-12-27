//! Selection is distinct from the current EVT target. Both real-time and paused
//! turns use the character recovery counters from party.bin.
use super::{
    super::{Player, PlayerSettings},
    Party,
};
use crate::mm6::game::actors::{Actor, combat::EnemyTurns, projectile::Flight};
use crate::mm6::game::sprites::AnimationState;
use crate::mm6::{
    game::{
        save::ActiveSave,
        ui::{UiMode, UiState},
    },
    screens::runtime::{ScreenActions, ScreenLayers},
};
use bevy::prelude::*;
use openmm_data::assets::monsters::behavior::{ACTION_TICKS, MOVE_TICKS, initiative, opening_delays};
use openmm_data::save::character::{PASS_RECOVERY, RECOVERY_PER_SECOND, can_act};

#[test]
fn rotation_skips_sleepers_and_delayed_members() {
    let mut party = Party::default();
    party.members[1].conditions = 1 << 2;
    let delays = [0, 0, 10, 0];
    assert_eq!(party.next_ready(&delays), Some(3));
    party.active = 3;
    assert_eq!(
        party.target_indices(openmm_data::enums::EvtTargetCharacter::Active),
        vec![3]
    );
    assert_eq!(party.next_ready(&delays), Some(0));
    assert_eq!(party.next_ready(&[3, 0, 4, 8]), None);
    assert_eq!(party.first_delay(&[3, 0, 4, 8]), Some(3));
}

#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub(crate) enum Command {
    Select(usize),
    Portrait(usize),
    Next,
    Attack(Option<Entity>),
    Yell,
    Pass,
}
impl Party {
    pub fn capable(&self, i: usize) -> bool {
        self.members.get(i).is_some_and(|m| can_act(m.conditions) && m.hp > 0)
    }
    fn next_ready(&self, delays: &[i16; 4]) -> Option<usize> {
        (1..=self.members.len())
            .map(|n| (self.active + n) % self.members.len())
            .find(|&i| self.capable(i) && delays[i] <= 0)
    }
    // MM6.exe 0x404d96 compares party IDs when two actions are due together.
    // Manual cycling still starts at the next portrait.
    fn ready_in_order(&self, delays: &[i16; 4], paused: bool) -> Option<usize> {
        if paused {
            (0..self.members.len()).find(|&i| self.capable(i) && delays[i] <= 0)
        } else {
            self.next_ready(delays)
        }
    }
    fn first_delay(&self, delays: &[i16; 4]) -> Option<i16> {
        delays
            .iter()
            .enumerate()
            .filter(|(i, _)| self.capable(*i))
            .map(|(_, d)| *d)
            .min()
    }
}
#[derive(Resource, Default)]
pub(crate) struct Round {
    remainder: f32,
    half_ticks: [bool; 4],
    in_battle: bool,
    movement: u16,
    budget: u16,
    pub(crate) step: Step,
    pub(crate) dispatch: Option<f32>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Step {
    #[default]
    Waiting,
    Move(u16),
    Combat(u16),
    // All pending actions animate together while initiative is held.
    Enemy(u16),
}

/// Independent message readers can see an attack even when the party
/// command reader rejected it. Check the same turn before committing an action.
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct TurnInput<'w, 's> {
    round: Option<Res<'w, Round>>,
    flights: Query<'w, 's, &'static Flight>,
}

impl TurnInput<'_, '_> {
    pub(crate) fn blocked(&self, mode: UiMode, party: &Party, save: &ActiveSave) -> bool {
        mode == UiMode::TurnBattle
            && (self.round.as_ref().is_some_and(|r| !r.awaiting_input(party, save))
                || self.flights.iter().any(Flight::combat))
    }
}

impl Round {
    // Carry half ticks across frames so the 50% bonus works at high frame rates.
    fn recover(&mut self, save: &mut ActiveSave, ticks: i16) {
        for (c, half) in save.party.characters.iter_mut().zip(&mut self.half_ticks) {
            let fast = c.recovery_delay > 0 && c.gear_bonuses().recovery;
            let extra = if fast {
                (i32::from(ticks) + i32::from(*half)) / 2
            } else {
                0
            };
            c.recovery_delay = c
                .recovery_delay
                .saturating_sub(ticks)
                .saturating_sub(extra as i16)
                .max(0);
            *half = fast && c.recovery_delay > 0 && (*half ^ (ticks % 2 != 0));
        }
    }
    pub(crate) fn advance_recovery(&mut self, save: &mut ActiveSave, seconds: f32) {
        if save.party.characters.iter().all(|c| c.recovery_delay <= 0) {
            return;
        }
        self.remainder += seconds * RECOVERY_PER_SECOND;
        let ticks = self.remainder as i16;
        self.remainder -= f32::from(ticks);
        if ticks > 0 {
            self.recover(save, ticks);
        }
    }

    pub(crate) fn awaiting_input(&self, party: &Party, save: &ActiveSave) -> bool {
        self.in_battle
            && self.movement == 0
            && party.capable(party.active)
            && save.party.characters[party.active].recovery_delay <= 0
    }

    pub(crate) fn first_movement_frame(&self) -> bool {
        matches!(self.step, Step::Move(n) if self.movement+n == MOVE_TICKS)
    }

    pub(crate) fn walking_allowed(&self) -> bool {
        !self.in_battle || matches!(self.step, Step::Move(_))
    }

    fn begin(&mut self) {
        self.in_battle = true;
        self.movement = MOVE_TICKS;
        self.budget = ACTION_TICKS;
        self.step = Step::Waiting;
        self.remainder = 0.;
    }
    fn frame_ticks(&mut self, delta: f32) -> u16 {
        self.remainder += delta * RECOVERY_PER_SECOND;
        let ticks = self.remainder as u16;
        self.remainder -= f32::from(ticks);
        ticks
    }

    fn advance(&mut self, delta: f32, delay: u16) {
        self.step = Step::Waiting;
        if self.movement > 0 {
            let ticks = self.frame_ticks(delta);
            let n = self.movement.min(ticks);
            self.movement -= n;
            if n > 0 {
                self.step = Step::Move(n);
            }
        } else {
            // 0x406770 runs to the next event in one call.
            let n = self.budget.min(delay);
            self.budget -= n;
            self.step = Step::Combat(n);
        }
    }
}

pub(crate) fn fixed_step(
    mut round: ResMut<Round>,
    (ui, layers): (Res<UiState>, Res<ScreenLayers>),
    mut party: ResMut<Party>,
    mut save: ResMut<ActiveSave>,
    (time, mut clock): (Res<Time>, ResMut<crate::mm6::game::state::GameTime>),
    flights: Query<&Flight>,
    enemies: EnemyTurns,
) {
    round.step = Step::Waiting;
    round.dispatch = None;
    if ui.mode != UiMode::TurnBattle || !round.in_battle || layers.top_modal_id() != Some("turnbattle") {
        return;
    }
    // A missile from a shorter action must not stall its peers.
    if round.movement == 0 && enemies.animating(clock.ticks()) {
        round.step = Step::Enemy(round.frame_ticks(time.delta_secs()));
        return;
    }
    if round.movement > 0 {
        if !flights.iter().any(Flight::combat) {
            round.advance(time.delta_secs(), 0);
        }
        return;
    }
    let delays = std::array::from_fn(|i| {
        let c = &save.party.characters[i];
        if c.recovery_delay > 0 && c.gear_bonuses().recovery {
            ((2 * i32::from(c.recovery_delay) - i32::from(round.half_ticks[i]) + 2) / 3) as i16
        } else {
            c.recovery_delay
        }
    });
    let Some(delay) = party.first_delay(&delays) else {
        return;
    };
    if delay <= 0 {
        return;
    }
    let next = enemies.next(clock.ticks()).unwrap_or(u16::MAX);
    // 0x405F7B finishes all zero-delay entries, including ties on tick 100.
    // 0x40640F waits for outstanding projectiles before starting movement.
    if round.budget == 0 && next > 0 {
        if !flights.iter().any(Flight::combat) {
            clock.advance_turn();
            round.begin();
            round.advance(time.delta_secs(), 0);
        }
        return;
    }
    // 0x404D71 orders party before monsters on ties. The opening dispatch
    // (0x406390) starts actions without aging them. Later calls (0x406A13)
    // also advance the animations on the dispatch frame.
    if next < delay as u16 && next <= round.budget {
        round.dispatch = Some(if round.budget == ACTION_TICKS {
            0.
        } else {
            f32::from(round.frame_ticks(time.delta_secs())) / RECOVERY_PER_SECOND
        });
    }
    round.advance(time.delta_secs(), next.min(delay as u16));
    if let Step::Combat(ticks) = round.step {
        round.recover(&mut save, ticks as i16);
        let delays = save.party.characters.each_ref().map(|c| c.recovery_delay);
        if let Some(i) = party.ready_in_order(&delays, true) {
            party.active = i;
        }
    }
}

pub(crate) fn simulation(ui: Res<UiState>, layers: Option<Res<ScreenLayers>>, round: Option<Res<Round>>) -> bool {
    if ui.mode == UiMode::TurnBattle {
        return round.is_some_and(|r| matches!(r.step, Step::Move(_) | Step::Combat(_)))
            && layers.is_some_and(|l| l.top_modal_id() == Some("turnbattle"));
    }
    crate::mm6::game::ui::is_world_mode(ui, layers)
}

#[test]
fn movement_and_combat_do_not_spend_each_others_ticks() {
    let mut round = Round::default();
    round.begin();
    round.advance(0.5, 2);
    assert_eq!(round.step, Step::Move(64));
    round.advance(0.1, 2);
    assert_eq!(round.step, Step::Combat(2));
    round.advance(1., 0);
    assert_eq!(round.step, Step::Combat(0));
    round.advance(1., 130);
    assert_eq!(round.step, Step::Combat(98));
    assert_eq!(round.budget, 0);
    round.begin();
    round.advance(1., 32);
    assert_eq!(round.step, Step::Move(64));
}
pub(crate) fn update(
    assets: Res<crate::mm6::assets::GameAssets>,
    clock: Res<crate::mm6::game::state::GameTime>,
    mut actors: Query<(&mut Actor, Option<&Transform>, Option<&mut AnimationState>)>,
    player: Query<&Transform, With<Player>>,
    settings: Option<Res<PlayerSettings>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    flights: Query<&Flight>,
    mut commands: MessageReader<Command>,
    mut reactions: Option<MessageWriter<crate::mm6::game::events::reactions::Reaction>>,
    mut party: ResMut<Party>,
    mut save: ResMut<ActiveSave>,
    mut round: ResMut<Round>,
    ui: Res<UiState>,
    layers: Res<ScreenLayers>,
    time: Res<Time>,
    mut actions: MessageWriter<ScreenActions>,
) {
    let paused = ui.mode == UiMode::TurnBattle;
    let inspecting = matches!(layers.top_modal_id(), Some("spellbook" | "chdetails" | "chest"));
    if !paused && ui.mode != UiMode::NpcDialogue && !inspecting && round.in_battle {
        *round = Round::default();
    }
    if paused && !inspecting && !round.in_battle && layers.top_modal_id() == Some("turnbattle") {
        round.begin();
        let data = assets.data();
        if let (Some(db), Some(growth)) = (&data.items_table, &data.growth) {
            let recoveries = std::array::from_fn(|i| {
                let c = &save.party.characters[i];
                (party.capable(i) && c.recovery_delay <= 0)
                    .then(|| c.melee_initiative(db, growth, clock.total_minutes()))
            });
            for (c, d) in save.party.characters.iter_mut().zip(opening_delays(recoveries)) {
                if d != 0 {
                    c.recovery_delay = d;
                }
            }
        }
        let mut rng = super::creation::SplitMix64::seeded();
        for (mut actor, _, _) in &mut actors {
            if actor.hostile && actor.hp > 0 && actor.attack_timer <= 0. {
                actor.attack_timer = f32::from(initiative(rng.next_u64())) / RECOVERY_PER_SECOND;
            }
        }
    }
    if paused && !inspecting && (round.movement != 0 || flights.iter().any(Flight::combat)) {
        commands.clear();
        return;
    }
    if !inspecting
        && (if paused {
            layers.top_modal_id() != Some("turnbattle")
        } else {
            ui.mode != UiMode::World || layers.has_modal()
        })
    {
        commands.clear();
        return;
    }
    if !inspecting && !paused {
        round.advance_recovery(&mut save, time.delta_secs());
    }
    let mut delays = save.party.characters.each_ref().map(|c| c.recovery_delay);
    for &command in commands.read() {
        let next = match command {
            Command::Yell if !inspecting && party.capable(party.active) => {
                use crate::mm6::game::events::reactions::{Kind, Reaction};
                if let Some(output) = reactions.as_mut() {
                    output.write(Reaction {
                        member: party.active,
                        kind: Kind::Animation(65),
                    });
                }
                // MM6 0x4326A0 only makes nearby bystanders scatter outside turn mode.
                if !paused && let (Ok(player), Some(settings)) = (player.single(), settings.as_ref()) {
                    let mut rng = super::creation::SplitMix64::seeded();
                    for (mut actor, tf, animation) in &mut actors {
                        let (Some(tf), Some(mut animation)) = (tf, animation) else {
                            continue;
                        };
                        if actor.hostile
                            || actor.hp <= 0
                            || actor.move_speed < 1.
                            || actor.effects.incapacitated(clock.ticks())
                        {
                            continue;
                        }
                        let delta = actor.party_delta(tf.translation, player.translation, settings.eye_height);
                        let distance = delta.length();
                        if distance >= 512. {
                            continue;
                        }
                        // 0x402FA2 caps the retreat at 256 ticks and varies its direction.
                        let duration = (distance / actor.move_speed).min(2.);
                        let angle = (rng.index(512) as f32 - 256.) * std::f32::consts::TAU / 2048.;
                        let away = Quat::from_rotation_y(angle) * delta.with_y(0.).try_normalize().unwrap_or(Vec3::X);
                        actor.wander_target = tf.translation + away * actor.move_speed * duration;
                        actor.wander_timer = duration;
                        *animation = AnimationState::Walking;
                    }
                }
                continue;
            }
            Command::Portrait(i)
                if !paused
                    && !inspecting
                    && i < delays.len()
                    && i != party.active
                    && keys
                        .as_ref()
                        .is_some_and(|k| k.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight])) =>
            {
                // 0x48A470 swaps whole character records and follows the selected character.
                let old = party.active;
                party.members.swap(old, i);
                save.party.characters.swap(old, i);
                delays.swap(old, i);
                Some(i)
            }
            Command::Portrait(i) if i == party.active && !inspecting => {
                actions.write(ScreenActions {
                    actions: vec![
                        r#"ShowScreen("chdetails")"#.into(),
                        r#"ShowScreen("chdetails_stats")"#.into(),
                    ],
                });
                continue;
            }
            Command::Portrait(i) | Command::Select(i)
                if i < delays.len() && (inspecting || (party.capable(i) && delays[i] <= 0)) =>
            {
                Some(i)
            }
            Command::Next => party.next_ready(&delays),
            Command::Pass if paused && !inspecting && party.capable(party.active) && delays[party.active] <= 0 => {
                delays[party.active] = PASS_RECOVERY;
                save.party.characters[party.active].recovery_delay = PASS_RECOVERY;
                party.ready_in_order(&delays, paused)
            }
            _ => None,
        };
        if let Some(i) = next {
            party.active = i;
        }
    }
    if !inspecting
        && (!party.capable(party.active) || delays[party.active] > 0)
        && let Some(i) = party.ready_in_order(&delays, paused)
    {
        party.active = i;
    }
}

#[test]
fn thirty_hz_turn_matches_native_indoor_and_outdoor_strides() {
    use openmm_data::assets::monsters::behavior::turn_stride;
    for (x, y, expected) in [
        (1., 0., [226, 0]),
        (-1., 0., [-241, 0]),
        (1., 1., [162, 162]),
        (3., 2., [192, 128]),
    ] {
        let mut round = Round::default();
        round.begin();
        let mut pos = [0, 0];
        for _ in 0..15 {
            round.advance(1. / 30., 0);
            let Step::Move(ticks) = round.step else {
                panic!("movement ended early")
            };
            let [dx, dy, _] = turn_stride(150, false, true, ticks, [x, y, 0.]);
            pos[0] += dx;
            pos[1] += dy;
        }
        assert_eq!(round.movement, 0);
        assert_eq!(pos, expected);
    }
}
