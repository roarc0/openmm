//! MM6.exe 0x4A6D54. The Control Center movie is shared, but the
//! destination depends on which special house the event selected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ending {
    ControlCenter { victory: bool },
    ImmediateControl,
    ImmediateExplosion,
    Dome,
    FinalSequence,
    Explosion,
    Victory,
    Loss,
}

impl Ending {
    pub fn start(victory: bool) -> Self {
        Self::ControlCenter { victory }
    }

    /// House 602 bypasses the acknowledgement loop at MM6.exe 0x4A7304.
    pub fn immediate_loss() -> Self {
        Self::ImmediateControl
    }

    pub(crate) fn screen(self) -> &'static str {
        match self {
            Self::ControlCenter { .. } | Self::ImmediateControl => "ending_control",
            Self::Dome => "ending_dome",
            Self::FinalSequence => "ending_sequence",
            Self::Explosion | Self::ImmediateExplosion => "ending_explosion",
            Self::Victory => "ending_victory",
            Self::Loss => "ending_loss",
        }
    }

    pub(crate) fn next(self) -> Option<Self> {
        match self {
            Self::ControlCenter { victory: true } => Some(Self::Dome),
            Self::ControlCenter { victory: false } => Some(Self::Explosion),
            Self::Dome => Some(Self::FinalSequence),
            Self::FinalSequence => Some(Self::Victory),
            Self::Explosion => Some(Self::Loss),
            Self::ImmediateControl => Some(Self::ImmediateExplosion),
            Self::Victory | Self::Loss | Self::ImmediateExplosion => None,
        }
    }
}

use super::{UiMode, UiState};
use crate::mm6::{
    assets::GameAssets,
    game::{player::party::Party, state::GameTime},
    screens::{PropertyRegistry, PropertySource, fonts::GameFonts},
};
use bevy::prelude::*;
use openmm_data::{global_text::Label, utils::time};

struct ResultPage {
    title: String,
    members: [String; 4],
    story: Vec<String>,
    elapsed: String,
    score: String,
}

impl PropertySource for ResultPage {
    fn source_name(&self) -> &str {
        "ending"
    }
    fn resolve(&self, path: &str) -> Option<String> {
        match path {
            "title" => Some(self.title.clone()),
            "elapsed" => Some(self.elapsed.clone()),
            "score" => Some(self.score.clone()),
            _ => {
                let (kind, index) = path.split_once('_')?;
                let index = index.parse::<usize>().ok()?;
                match kind {
                    "member" => self.members.get(index).cloned(),
                    "story" => self.story.get(index).cloned(),
                    _ => None,
                }
            }
        }
    }
}

// 0x4A6FA2 subtracts the campaign's initial 09:00. 0x4A710D–0x4A714C
// divides the party's combined experience by whole days, with minimum divisor 1.
fn score(party: &Party, clock: &GameTime) -> (u64, u32) {
    let days = clock
        .total_minutes()
        .saturating_sub(GameTime::default().total_minutes())
        / time::MINS_PER_DAY;
    let experience = party
        .members
        .iter()
        .map(|m| m.experience as u64)
        .fold(0u64, u64::wrapping_add);
    (days, (experience / days.max(1)) as u32)
}

fn result_page(victory: bool, game: &GameAssets, fonts: &GameFonts, party: &Party, clock: &GameTime) -> ResultPage {
    let label = |key| game.data().text.get(key).unwrap_or_default();
    let members = party.members.each_ref().map(|m| {
        label(Label::EndingMember)
            .replacen("%s", &m.name, 1)
            .replacen("%u", &m.level.to_string(), 1)
            .replacen("%s", m.class.name(), 1)
    });
    let (days, points) = score(party, clock);
    let months = days / time::DAYS_PER_MONTH;
    let years = months / time::MONTHS_PER_YEAR;
    let months = months % time::MONTHS_PER_YEAR;
    let days = days % time::DAYS_PER_MONTH;
    let unit = |n, singular, plural| label(if n == 1 { singular } else { plural });
    let elapsed = format!(
        "{} {years} {}, {months} {}, {days} {}",
        label(Label::TimeSavingEnroth),
        unit(years, Label::Year, Label::Years),
        unit(months, Label::Month, Label::Months),
        unit(days, Label::Day, Label::Days)
    );
    let mut story = Vec::new();
    // The first blank line in win.str and lose.str is included in the RON offsets.
    let strings = openmm_data::evt::parse_str_table(game.assets(), if victory { "win" } else { "lose" });
    for text in strings {
        super::journal::wrap(&text, |s| fonts.measure(s, "endgame") <= 493, &mut story);
    }
    ResultPage {
        title: label(Label::Congratulations).to_owned(),
        members,
        story,
        elapsed,
        score: label(Label::Score).replace("%lu", &points.to_string()),
    }
}

pub(super) fn register_result(
    ui: Res<UiState>,
    game: Res<GameAssets>,
    fonts: Res<GameFonts>,
    party: Res<Party>,
    clock: Res<GameTime>,
    mut registry: ResMut<PropertyRegistry>,
) {
    let victory = ui.mode == UiMode::Ending(Ending::Victory);
    registry.register(Box::new(result_page(victory, &game, &fonts, &party, &clock)));
}

#[test]
#[ignore = "uses the installed MM6 text, result stories and endgame font"]
fn ending_score_and_story_use_original_data() {
    let game = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let fonts = GameFonts::load(&game);
    assert_eq!(fonts.get("endgame").unwrap().height, 20);
    let mut party = Party::default();
    for m in &mut party.members {
        m.experience = 100;
    }
    let mut clock = GameTime::default();
    assert_eq!(score(&party, &clock), (0, 400));
    clock.advance_hours(47.);
    assert_eq!(score(&party, &clock), (1, 400));
    clock.advance_hours(1.);
    let win = result_page(true, &game, &fonts, &party, &clock);
    let loss = result_page(false, &game, &fonts, &party, &clock);
    assert_eq!(win.score, "Your score: 200");
    assert_eq!(win.elapsed, "Time saving Enroth: 0 Years, 0 Months, 2 Days");
    assert!(!win.story.is_empty() && win.story.len() <= 8, "{:?}", win.story);
    assert!(!loss.story.is_empty() && loss.story.len() <= 12);
    assert_ne!(win.story, loss.story);
}
