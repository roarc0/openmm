//! Selection is distinct from the current EVT target. Both real-time and paused
//! turns use the character recovery counters from party.bin.
use super::Party;
use crate::{
    game::{
        save::ActiveSave,
        ui::{UiMode, UiState},
    },
    screens::runtime::{ScreenActions, ScreenLayers},
};
use bevy::prelude::*;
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
    advancing: bool,
}
pub(crate) fn simulation(ui: Res<UiState>, layers: Option<Res<ScreenLayers>>, round: Option<Res<Round>>) -> bool {
    if ui.mode == UiMode::TurnBattle {
        return round.is_some_and(|r| r.advancing) && layers.is_some_and(|l| l.top_modal_id() == Some("turnbattle"));
    }
    crate::game::ui::is_world_mode(ui, layers)
}
pub(crate) fn update(
    mut commands: MessageReader<Command>,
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
    let mut delays = save.party.characters.each_ref().map(|c| c.recovery_delay);
    if !inspecting && (!paused || round.advancing) && delays.iter().any(|&v| v > 0) {
        round.remainder += time.delta_secs() * RECOVERY_PER_SECOND;
        let ticks = round.remainder as i16;
        round.remainder -= f32::from(ticks);
        if ticks > 0 {
            for (c, d) in save.party.characters.iter_mut().zip(&mut delays) {
                *d = d.saturating_sub(ticks).max(0);
                c.recovery_delay = *d;
            }
        }
    }
    for &command in commands.read() {
        let next = match command {
            Command::Portrait(i) if i == party.active && !inspecting => {
                actions.write(ScreenActions {
                    actions: vec![
                        r#"ShowScreen("chdetails")"#.into(),
                        r#"ShowScreen("chdetails_inventory")"#.into(),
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
                party.next_ready(&delays)
            }
            _ => None,
        };
        if let Some(i) = next {
            party.active = i;
        }
    }
    if !inspecting {
        if (!party.capable(party.active) || delays[party.active] > 0)
            && let Some(i) = party.next_ready(&delays)
        {
            party.active = i;
        }
        round.advancing = paused && party.first_delay(&delays).is_some_and(|d| d > 0);
    }
}
