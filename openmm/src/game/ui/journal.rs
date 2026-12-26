//! Read-only journal views over live party and event state.
use crate::{
    assets::GameAssets,
    game::state::WorldState,
    screens::{PropertyRegistry, PropertySource, fonts::GameFonts, runtime::ScreenLayers},
};
use bevy::prelude::*;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Section {
    #[default]
    Quests,
    Notes,
}

#[derive(Resource, Default)]
pub(crate) struct Journal {
    section: Section,
    page: usize,
}

impl Journal {
    pub fn select(&mut self, section: Section) {
        self.section = section;
        self.page = 0;
    }

    pub fn turn(&mut self, delta: isize) {
        self.page = self.page.saturating_add_signed(delta);
    }
}

const ROWS: usize = 14;

#[derive(Default, Clone, PartialEq)]
pub(crate) struct View {
    title: &'static str,
    lines: Vec<String>,
    page: usize,
}

impl PropertySource for View {
    fn source_name(&self) -> &str {
        "journal"
    }
    fn resolve(&self, path: &str) -> Option<String> {
        match path {
            "title" => Some(self.title.into()),
            "paper" => Some(if self.title == "Quests" { "quest_bg" } else { "note_bg" }.into()),
            "page" => Some(format!(
                "{} / {}",
                self.page + 1,
                self.lines.len().div_ceil(ROWS).max(1)
            )),
            _ => {
                let row = path.parse::<usize>().ok()?;
                if row >= ROWS {
                    return None;
                }
                self.lines.get(self.page * ROWS + row).cloned()
            }
        }
    }
}

fn entries(ids: &std::collections::HashSet<i32>, label: impl Fn(u16) -> Option<String>) -> Vec<String> {
    let mut ids: Vec<_> = ids.iter().filter_map(|&id| u16::try_from(id).ok()).collect();
    ids.sort_unstable();
    ids.into_iter()
        .filter_map(label)
        .filter(|s| !s.trim().is_empty())
        .collect()
}

pub(super) fn wrap(text: &str, fits: impl Fn(&str) -> bool, lines: &mut Vec<String>) {
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && !fits(&format!("{line} {word}")) {
            lines.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        for c in word.chars() {
            line.push(c);
            if line.len() > c.len_utf8() && !fits(&line) {
                line.pop();
                lines.push(std::mem::take(&mut line));
                line.push(c);
            }
        }
    }
    if !line.is_empty() {
        lines.push(line);
    }
}

pub(crate) fn update(
    layers: Res<ScreenLayers>,
    mut journal: ResMut<Journal>,
    world: Option<Res<WorldState>>,
    assets: Res<GameAssets>,
    fonts: Res<GameFonts>,
    mut registry: ResMut<PropertyRegistry>,
    mut previous: Local<View>,
) {
    if !layers.screens.contains_key("journal") {
        return;
    }
    let Some(world) = world else {
        return;
    };
    if !journal.is_changed() && !layers.is_changed() && !world.is_changed() && !fonts.is_changed() {
        return;
    }
    let vars = &world.game_vars;
    let (title, items) = match journal.section {
        Section::Quests => (
            "Quests",
            entries(&vars.quest_bits, |id| {
                assets.quests().journal_text(id).map(str::to_owned)
            }),
        ),
        Section::Notes => (
            "Autonotes",
            entries(&vars.autonotes, |id| Some(assets.autonotes()?.get(id)?.text.clone())),
        ),
    };
    let mut lines = Vec::new();

    for item in items {
        if !lines.is_empty() && !lines.len().is_multiple_of(ROWS) {
            lines.push(String::new());
        }
        wrap(&item, |s| fonts.measure(s, "autonote") <= 360, &mut lines);
    }

    let page = journal.page.min(lines.len().saturating_sub(1) / ROWS);
    if journal.page != page {
        journal.page = page;
    }
    let view = View { title, lines, page };
    if *previous != view {
        *previous = view.clone();
        registry.register(Box::new(view));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn journal_tracks_evt_changes() {
        use crate::game::state::{state::GameVariables, variables};
        use openmm_data::enums::EvtVariable;
        let mut vars = GameVariables::default();
        let mut party = crate::game::player::party::Party::default();
        for id in [5, 2, 5] {
            variables::add_variable(&mut vars, &mut party, EvtVariable::AUTONOTES_BITS, id);
        }
        let labels = |id: u16| Some(id.to_string());
        assert_eq!(entries(&vars.autonotes, labels), ["2", "5"]);
        variables::subtract_variable(&mut vars, &mut party, EvtVariable::AUTONOTES_BITS, 2);
        assert_eq!(entries(&vars.autonotes, labels), ["5"]);
    }

    #[test]
    fn long_words_and_page_boundaries() {
        let mut lines = Vec::new();
        wrap("one two éééé", |s| s.chars().count() <= 3, &mut lines);
        assert_eq!(lines, ["one", "two", "ééé", "é"]);
        let view = View {
            title: "Test",
            lines: (0..=ROWS).map(|id| id.to_string()).collect(),
            page: 1,
        };
        assert_eq!(view.resolve("0"), Some(ROWS.to_string()));
        assert_eq!(view.resolve("1"), None);
        assert_eq!(view.resolve("page").as_deref(), Some("2 / 2"));
    }
}

#[cfg(test)]
#[test]
#[ignore = "requires installed MM6 game data"]
fn journal_resolves_live_asset_labels() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let fonts = GameFonts::load(&assets);
    assert!(fonts.measure("Quest", "autonote") > 0);
    let id = (1..=u16::MAX)
        .find(|&id| assets.quests().journal_text(id).is_some_and(|s| !s.trim().is_empty()))
        .unwrap();
    let mut app = App::new();
    app.insert_resource(assets)
        .insert_resource(fonts)
        .init_resource::<WorldState>()
        .init_resource::<Journal>()
        .init_resource::<PropertyRegistry>()
        .init_resource::<ScreenLayers>()
        .add_systems(Update, update);
    app.world_mut()
        .resource_mut::<ScreenLayers>()
        .screens
        .insert("journal".into(), crate::screens::Screen::new("journal"));
    app.world_mut()
        .resource_mut::<WorldState>()
        .game_vars
        .set_qbit(id.into());
    app.update();
    let first = app.world().resource::<PropertyRegistry>().resolve("journal.0").unwrap();
    assert!(
        app.world()
            .resource::<GameAssets>()
            .quests()
            .journal_text(id)
            .unwrap()
            .trim()
            .starts_with(&first)
    );
    app.world_mut()
        .resource_mut::<WorldState>()
        .game_vars
        .clear_qbit(id.into());
    app.update();
    assert_eq!(
        app.world()
            .resource::<PropertyRegistry>()
            .resolve("journal.0")
            .as_deref(),
        None
    );
}
