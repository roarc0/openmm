//! Read-only journal views over live party and event state.
use crate::{
    assets::GameAssets,
    game::{optional::OptionalWrite, sound::effects::PlayUiSoundEvent, state::WorldState},
    screens::{
        PropertyRegistry, PropertySource,
        fonts::GameFonts,
        runtime::{RuntimeElement, ScreenLayers},
    },
};
use bevy::prelude::*;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Section {
    #[default]
    Quests,
    Notes,
    NoteTab(usize),
}

#[derive(Resource, Default)]
pub(crate) struct Journal {
    section: Section,
    page: usize,
}

impl Section {
    fn tab(self) -> Option<usize> {
        match self {
            Self::Quests => None,
            Self::Notes => Some(0),
            Self::NoteTab(index) => Some(index),
        }
    }
}

impl Journal {
    pub fn select(&mut self, section: Section) {
        if matches!(section, Section::NoteTab(_))
            && (self.section.tab().is_none() || self.section.tab() == section.tab())
        {
            return;
        }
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
    title: String,
    tab: Option<usize>,
    lines: Vec<String>,
    page: usize,
}

impl PropertySource for View {
    fn source_name(&self) -> &str {
        "journal"
    }
    fn resolve(&self, path: &str) -> Option<String> {
        match path {
            "title" => Some(self.title.clone()),
            "paper" => Some(if self.tab.is_none() { "quest_bg" } else { "note_bg" }.into()),
            _ if path.starts_with("tab") => {
                let index = path.strip_prefix("tab")?.parse::<usize>().ok()?;
                let sprite = [1, 2, 3, 5, 4].get(index)?;
                let state = if self.tab == Some(index) { "on" } else { "off" };
                Some(format!("anot{sprite}{state}"))
            }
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

pub(crate) fn wrap(text: &str, fits: impl Fn(&str) -> bool, lines: &mut Vec<String>) {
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

#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct JournalUi<'w, 's> {
    nodes: Query<'w, 's, (&'static RuntimeElement, &'static mut Node)>,
    sounds: Option<MessageWriter<'w, PlayUiSoundEvent>>,
    previous: Local<'s, View>,
}

pub(crate) fn update(
    layers: Res<ScreenLayers>,
    mut journal: ResMut<Journal>,
    world: Option<Res<WorldState>>,
    assets: Res<GameAssets>,
    fonts: Res<GameFonts>,
    mut registry: ResMut<PropertyRegistry>,
    mut ui: JournalUi,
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
    use openmm_data::global_text::Label;
    let tab = journal.section.tab();
    let (title, items) = if let Some(index) = tab {
        let notes = assets.autonotes();
        let items = assets
            .data()
            .note_tabs
            .ids(index)
            .iter()
            .filter(|&&id| vars.autonotes.contains(&i32::from(id)))
            .filter_map(|&id| Some(notes?.get(id)?.text.clone()))
            .collect();
        (Label::AutoNotes, items)
    } else {
        (
            Label::CurrentQuests,
            entries(&vars.quest_bits, |id| {
                assets.quests().journal_text(id).map(str::to_owned)
            }),
        )
    };
    let title = assets.data().text.get(title).unwrap_or_default().to_owned();
    // MM6.exe 0x40E446..0x40E648 draws selected tabs three pixels farther left.
    for (marker, mut node) in &mut ui.nodes {
        if marker.screen_id != "journal" {
            continue;
        }
        let Some(index) = marker
            .element_id
            .strip_prefix("note_tab_")
            .and_then(|s| s.parse::<usize>().ok())
        else {
            continue;
        };
        node.display = if tab.is_some() { Display::Flex } else { Display::None };
        let x = if tab == Some(index) { 415. } else { 418. };
        node.left = Val::Percent(x / crate::screens::REF_W * 100.);
    }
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
    let view = View {
        title,
        tab,
        lines,
        page,
    };
    if *ui.previous != view {
        // Native category switches use 75, successful page turns use 230.
        if matches!(journal.section, Section::NoteTab(_)) && ui.previous.tab.is_some() && ui.previous.tab != tab {
            ui.sounds.try_write(PlayUiSoundEvent { sound_id: 75 });
        } else if ui.previous.tab == tab
            && ui.previous.lines == view.lines
            && ui.previous.page != page
            && journal.is_changed()
        {
            ui.sounds.try_write(PlayUiSoundEvent { sound_id: 230 });
        }
        *ui.previous = view.clone();
        registry.register(Box::new(view));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn note_tab_switches_reset_the_page_without_reopening_the_book() {
        let mut journal = Journal::default();
        journal.select(Section::NoteTab(3));
        assert_eq!(journal.section, Section::Quests);
        journal.select(Section::Notes);
        journal.turn(2);
        journal.select(Section::NoteTab(0));
        assert_eq!(journal.page, 2);
        journal.select(Section::NoteTab(3));
        assert_eq!(journal.page, 0);
        let view = View {
            tab: journal.section.tab(),
            ..default()
        };
        assert_eq!(view.resolve("tab3").as_deref(), Some("anot5on"));
        assert_eq!(view.resolve("tab4").as_deref(), Some("anot4off"));
    }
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
            title: "Test".into(),
            tab: None,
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

    let vars = &mut app.world_mut().resource_mut::<WorldState>();
    vars.game_vars.autonotes.extend([1, 54]);
    app.world_mut().resource_mut::<Journal>().select(Section::Notes);
    app.update();
    let registry = app.world().resource::<PropertyRegistry>();
    assert_eq!(registry.resolve("journal.title").as_deref(), Some("Auto Notes"));
    assert!(registry.resolve("journal.0").unwrap().contains("Cure Wounds"));
    app.world_mut().resource_mut::<Journal>().select(Section::NoteTab(1));
    app.update();
    let registry = app.world().resource::<PropertyRegistry>();
    assert!(registry.resolve("journal.0").unwrap().contains("Hit points"));
}
