//! Read-only journal views over live party and event state.
use crate::mm6::{
    assets::GameAssets,
    game::{optional::OptionalWrite, sound::effects::PlayUiSoundEvent, state::WorldState},
    screens::{
        PropertyRegistry, PropertySource,
        fonts::GameFonts,
        runtime::{RuntimeElement, RuntimeText, ScreenLayers},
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

// MM6.exe 0x40E1ED, 0x40E330 and 0x40E878. Both books count entries,
// measuring their text at font height minus three (0x442EB8).
const TOP: usize = 70;
const LIMIT: usize = 264;
const GAP: usize = 24;
const ROWS: usize = 20;

#[derive(Default, Clone, PartialEq)]
struct Page {
    lines: Vec<(usize, String)>,
    dividers: Vec<usize>,
}

fn paginate(items: Vec<String>, stride: usize, fits: impl Fn(&str) -> bool) -> Vec<Page> {
    let mut pages = Vec::new();
    let mut page = Page::default();
    let mut y = TOP;
    for item in items {
        let mut lines = Vec::new();
        wrap(&item, &fits, &mut lines);
        if lines.is_empty() {
            continue;
        }
        // Keep ordinary entries together. Allow unusually long translations
        // to continue on another page without dropping their last lines.
        if !page.lines.is_empty() && (y + lines.len() * stride > LIMIT || page.lines.len() + lines.len() > ROWS) {
            pages.push(std::mem::take(&mut page));
            y = TOP;
        }
        for line in lines {
            if y + stride > LIMIT || page.lines.len() == ROWS {
                pages.push(std::mem::take(&mut page));
                y = TOP;
            }
            page.lines.push((y, line));
            y += stride;
        }
        page.dividers.push(y + 12);
        y += GAP;
    }
    pages.push(page);
    pages
}

#[derive(Default, Clone, PartialEq)]
pub(crate) struct View {
    title: String,
    tab: Option<usize>,
    pages: Vec<Page>,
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
            "page" => Some(format!("{} / {}", self.page + 1, self.pages.len().max(1))),
            _ => {
                let row = path.parse::<usize>().ok()?;
                if row >= ROWS {
                    return None;
                }
                self.pages.get(self.page)?.lines.get(row).map(|(_, text)| text.clone())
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
    nodes: Query<
        'w,
        's,
        (
            &'static RuntimeElement,
            &'static mut Node,
            Option<&'static mut RuntimeText>,
        ),
    >,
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
    let stride = fonts.get("autonote").map_or(18, |font| {
        usize::from(font.height).saturating_sub(3).clamp(10, LIMIT - TOP)
    });
    let pages = paginate(items, stride, |s| fonts.measure(s, "autonote") <= 360);
    let page = journal.page.min(pages.len() - 1);
    let current = &pages[page];
    for (marker, mut node, text) in &mut ui.nodes {
        if marker.screen_id != "journal" {
            continue;
        }
        let id = marker.element_id.as_str();
        if let Some(i) = id.strip_prefix("divider").and_then(|s| s.parse::<usize>().ok()) {
            if let Some(&y) = current.dividers.get(i) {
                node.display = Display::Flex;
                node.top = Val::Percent(y as f32 / crate::mm6::screens::REF_H * 100.);
            } else {
                node.display = Display::None;
            }
            continue;
        }
        if let Some(i) = id.strip_prefix("line").and_then(|s| s.parse::<usize>().ok()) {
            if let (Some((y, _)), Some(mut text)) = (current.lines.get(i), text) {
                text.set_top(*y as f32);
                node.display = Display::Flex;
            } else {
                node.display = Display::None;
            }
            continue;
        }
        // MM6.exe 0x40E446..0x40E648 draws selected tabs three pixels farther left.
        let Some(index) = marker
            .element_id
            .strip_prefix("note_tab_")
            .and_then(|s| s.parse::<usize>().ok())
        else {
            continue;
        };
        node.display = if tab.is_some() { Display::Flex } else { Display::None };
        let x = if tab == Some(index) { 415. } else { 418. };
        node.left = Val::Percent(x / crate::mm6::screens::REF_W * 100.);
    }
    if journal.page != page {
        journal.page = page;
    }
    let view = View {
        title,
        tab,
        pages,
        page,
    };
    if *ui.previous != view {
        // Native category switches use 75, successful page turns use 230.
        if matches!(journal.section, Section::NoteTab(_)) && ui.previous.tab.is_some() && ui.previous.tab != tab {
            ui.sounds.try_write(PlayUiSoundEvent { sound_id: 75 });
        } else if ui.previous.tab == tab
            && ui.previous.pages == view.pages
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
        use crate::mm6::game::state::{state::GameVariables, variables};
        use openmm_data::enums::EvtVariable;
        let mut vars = GameVariables::default();
        let mut party = crate::mm6::game::player::party::Party::default();
        for id in [5, 2, 5] {
            variables::add_variable(&mut vars, &mut party, EvtVariable::AUTONOTES_BITS, id);
        }
        let labels = |id: u16| Some(id.to_string());
        assert_eq!(entries(&vars.autonotes, labels), ["2", "5"]);
        variables::subtract_variable(&mut vars, &mut party, EvtVariable::AUTONOTES_BITS, 2);
        assert_eq!(entries(&vars.autonotes, labels), ["5"]);
    }

    #[test]
    fn entries_advance_past_dividers_and_move_to_the_next_page_intact() {
        let pages = paginate(vec!["abc".into(), "de".into(), "fghi".into()], 18, |s| s.len() <= 1);
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[0].dividers, [136, 196]);
        assert_eq!(pages[0].lines[3].0, 148);
        assert_eq!(pages[1].lines[0], (TOP, "f".into()));
        assert_eq!(pages[1].lines.len(), 4);
    }

    #[test]
    fn long_words_and_page_boundaries() {
        let mut lines = Vec::new();
        wrap("one two éééé", |s| s.chars().count() <= 3, &mut lines);
        assert_eq!(lines, ["one", "two", "ééé", "é"]);
        let view = View {
            title: "Test".into(),
            tab: None,
            pages: paginate(vec!["x".repeat(11)], 18, |s| s.len() <= 1),
            page: 1,
        };
        assert_eq!(view.resolve("0").as_deref(), Some("x"));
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
        .insert("journal".into(), crate::mm6::screens::Screen::new("journal"));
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
