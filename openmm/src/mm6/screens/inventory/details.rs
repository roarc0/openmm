//! Text bindings shared by the four character tabs.
use crate::mm6::{
    assets::GameAssets,
    game::{player::party::Party, save::ActiveSave},
    screens::{
        PropertyRegistry, PropertySource,
        fonts::GameFonts,
        interaction::ButtonState,
        runtime::{RuntimeElement, RuntimeText, ScreenLayers},
    },
};
use bevy::prelude::*;
use openmm_data::assets::global_text::{GlobalText, Label};

#[derive(Default)]
struct Stat {
    label: String,
    value: String,
    base: String,
    color: &'static str,
}

impl Stat {
    fn compared(current: i32, base: i32) -> Self {
        Self {
            value: current.to_string(),
            base: format!(" / {base}"),
            color: comparison_color(current, base),
            ..default()
        }
    }

    fn plain(value: String) -> Self {
        Self {
            value,
            color: "white",
            ..default()
        }
    }
}

pub(in crate::mm6::screens) fn comparison_color(current: i32, base: i32) -> &'static str {
    // 0x413ab8 compares the integer percentage, including the 25% boundary.
    match current.cmp(&base) {
        std::cmp::Ordering::Greater => "#00ff00",
        std::cmp::Ordering::Equal => "white",
        std::cmp::Ordering::Less if base <= 0 || i64::from(current) * 100 / i64::from(base) <= 25 => "#ff0000",
        std::cmp::Ordering::Less => "#ffff64",
    }
}

pub(in crate::mm6::screens) fn condition_color(mask: u32) -> &'static str {
    match openmm_data::save::character::primary_condition(mask) {
        0 | 1 | 3..=7 => "#00ff00",
        2 | 8 | 9 | 12 | 13 => "#e1cd23",
        10 | 11 | 14..=16 => "#ff2300",
        _ => "white",
    }
}

struct SkillRow {
    name: String,
    rank: String,
    mastery: String,
    ink: &'static str,
    group: usize,
    line: usize,
}

#[derive(Default)]
struct Skills {
    groups: [String; 4],
    level: String,
    empty: String,
    counts: [usize; 4],
    rows: Vec<SkillRow>,
}

// 0x415a08 compares the next price even when the skill is at the training cap.
fn skill_ink(rank: u8, points: i32, hovered: bool) -> &'static str {
    match (points > i32::from(rank & 0x3f), hovered) {
        (true, true) => "#00ff00",
        (false, true) => "#ff0000",
        (true, false) => "#00afff",
        (false, false) => "white",
    }
}

impl Skills {
    fn new(text: &GlobalText, skills: &[u8], points: i32, hovered: Option<usize>) -> Self {
        let local = |key| text.get(key).unwrap_or_default().to_owned();
        let mut sheet = Self {
            groups: [Label::Weapons, Label::Armor, Label::Magic, Label::Misc].map(local),
            level: local(Label::Level),
            empty: local(Label::NoneKnown),
            ..default()
        };
        // Keep the learned row index shared by hover, inspection and purchases.
        for (slot, rank, name) in text.learned_skills(skills) {
            let group = match slot {
                0..=7 => 0,
                8..=11 => 1,
                12..=20 => 2,
                _ => 3,
            };
            sheet.rows.push(SkillRow {
                name: name.into(),
                rank: (rank & 0x3f).to_string(),
                mastery: text.skill_mastery(rank).into(),
                ink: skill_ink(rank, points, hovered == Some(sheet.rows.len())),
                group,
                line: sheet.counts[group],
            });
            sheet.counts[group] += 1;
        }
        sheet
    }

    fn spacing(&self, group: usize) -> f32 {
        // Keep even a full list inside the frame above the tab buttons.
        let column = group % 2;
        let rows = self.counts[column].max(1) + self.counts[column + 2].max(1);
        14_f32.min((221. / rows as f32).floor())
    }

    fn header_y(&self, group: usize) -> f32 {
        if group < 2 {
            47.
        } else {
            75. + self.spacing(group) * self.counts[group - 2].max(1) as f32
        }
    }

    fn row_y(&self, row: &SkillRow) -> f32 {
        self.header_y(row.group) + self.spacing(row.group) * (row.line + 1) as f32
    }

    fn position(&self, text: &mut RuntimeText, fonts: &GameFonts) {
        let Some((kind, index)) = text.source.strip_prefix("sheet.").and_then(|s| s.split_once('_')) else {
            return;
        };
        let Ok(i) = index.parse::<usize>() else { return };
        let (group, y) = match kind {
            "group" | "level" | "empty" if i < 4 => (i, self.header_y(i) + if kind == "empty" { 14. } else { 0. }),
            "rank" | "skill" | "mastery" => {
                let Some(row) = self.rows.get(i) else { return };
                (row.group, self.row_y(row))
            }
            _ => return,
        };
        let x = if group % 2 == 0 { 24. } else { 248. };
        text.bounds.0 = x;
        text.bounds.1 = y;
        match kind {
            "rank" | "level" => text.bounds.0 += 206. - text.bounds.2,
            "skill" | "mastery" => {
                let row = &self.rows[i];
                let width = |s| fonts.measure(s, "lucida") as f32;
                let prefix = width(&row.name) + width(" ");
                let split = prefix.min(182. - width(&row.mastery).min(80.));
                if kind == "skill" {
                    text.bounds.2 = split - width(" ");
                } else {
                    text.bounds.0 += split;
                    text.bounds.2 = 182. - split;
                }
            }
            _ => {}
        }
    }
}

#[derive(Default)]
struct Lines {
    title: String,
    member: String,
    points: String,
    available: i32,
    stats: Vec<Stat>,
    skills: Skills,
    awards: Vec<String>,
    offset: usize,
}
impl PropertySource for Lines {
    fn source_name(&self) -> &str {
        "sheet"
    }
    fn resolve(&self, key: &str) -> Option<String> {
        match key {
            "title" => return Some(self.title.clone()),
            "points" => return Some(self.points.clone()),
            "member" => return Some(self.member.clone()),
            "available" => return Some(self.available.to_string()),
            "points_color" => return Some(if self.available == 0 { "white" } else { "#00ff00" }.into()),
            _ => {}
        }
        let (section, index) = key.split_once('_')?;
        let i = index.parse::<usize>().ok()?;
        let line = match section {
            "skill" => self.skills.rows.get(i).map(|row| &row.name),
            "mastery" => self.skills.rows.get(i).map(|row| &row.mastery),
            "ink" | "emphasis" => {
                let row = self.skills.rows.get(i)?;
                return Some(
                    if section == "emphasis" && row.ink == "white" {
                        "#ffff9b"
                    } else {
                        row.ink
                    }
                    .into(),
                );
            }
            "rank" => self.skills.rows.get(i).map(|row| &row.rank),
            "group" => self.skills.groups.get(i),
            "level" => Some(&self.skills.level),
            "empty" => (self.skills.counts.get(i) == Some(&0)).then_some(&self.skills.empty),
            "stat" => self.stats.get(i).map(|s| &s.label),
            "value" => self.stats.get(i).map(|s| &s.value),
            "base" => self.stats.get(i).map(|s| &s.base),
            "color" => return Some(self.stats.get(i)?.color.into()),
            "award" => self.awards.get(self.offset.checked_add(i)?),
            _ => return None,
        };
        Some(line.cloned().unwrap_or_default())
    }
}
#[derive(Message)]
pub(crate) struct ScrollAwards(pub isize);

pub(crate) fn update(
    layers: Res<ScreenLayers>,
    save: Res<ActiveSave>,
    clock: Res<crate::mm6::game::state::GameTime>,
    party: Res<Party>,
    assets: Res<GameAssets>,
    mut registry: ResMut<PropertyRegistry>,
    mut scroll: Local<(usize, usize)>,
    keys: Res<ButtonInput<KeyCode>>,
    mut arrows: MessageReader<ScrollAwards>,
    mut texts: Query<&mut RuntimeText>,
    fonts: Res<GameFonts>,
    mut buttons: Query<(&RuntimeElement, Ref<ButtonState>, &mut Node, &mut Visibility)>,
) {
    let clicked = arrows.read().map(|a| a.0).sum::<isize>();
    if layers.input_screen("chdetails").is_none() {
        scroll.1 = 0;
        return;
    }
    let awards = layers.input_screen("chdetails_awards").is_some();
    let delta = if awards {
        clicked + (keys.just_pressed(KeyCode::ArrowDown) as isize) - (keys.just_pressed(KeyCode::ArrowUp) as isize)
    } else {
        0
    };
    let skills = layers.input_screen("chdetails_skills").is_some();
    let skill_index = |el: &RuntimeElement| {
        if el.screen_id != "chdetails_skills" {
            return None;
        }
        el.element_id.strip_prefix("skill_")?.parse::<usize>().ok()
    };
    let focus_changed = skills
        && buttons
            .iter()
            .any(|(el, state, ..)| state.is_changed() && skill_index(el).is_some());
    if delta == 0 && !focus_changed && !layers.is_changed() && !party.is_changed() && !save.is_changed() {
        return;
    }
    use openmm_data::save::buffs::PartyBuff;
    let now = clock.total_minutes();
    let m = &party.members[party.active];
    let c = &save.party.characters[party.active];
    let data = assets.data();
    let label = |id| data.text.get(id).unwrap_or_default();
    use Label::*;
    let name = data.text.npc_title(&m.name, m.class.name());
    let mut lines = Lines {
        title: if skills {
            label(SkillsFor).to_owned()
        } else if awards {
            format!("{} {name}", label(AwardsFor))
        } else {
            name
        },
        member: m.name.clone(),
        points: format!("{}:", label(SkillPoints)),
        available: m.skill_points,
        ..default()
    };
    if skills {
        let hovered = buttons
            .iter()
            .find_map(|(el, state, ..)| if state.hovered() { skill_index(el) } else { None });
        lines.skills = Skills::new(&data.text, &m.skills, m.skill_points, hovered);
        for (el, _, mut node, mut vis) in &mut buttons {
            let Some(i) = skill_index(el) else { continue };
            let Some(row) = lines.skills.rows.get(i) else {
                *vis = Visibility::Hidden;
                continue;
            };
            // 0x415589 and 0x415658 put the second hit column two pixels left of its ink.
            let x = if row.group % 2 == 0 { 24. } else { 246. };
            super::super::dialogue::place(
                &mut node,
                x,
                lines.skills.row_y(row),
                204.,
                lines.skills.spacing(row.group),
            );
            *vis = Visibility::Inherited;
        }
    }
    for mut text in &mut texts {
        match text.source.as_str() {
            "sheet.points" => text.bounds.2 = 150. - fonts.measure(&lines.available.to_string(), "arrus") as f32 - 6.,
            "sheet.member" => {
                let prefix = (fonts.measure(&lines.title, "arrus") as f32 + 6.).min(200.);
                text.bounds.0 = 24. + prefix;
                text.bounds.2 = 270. - prefix;
            }
            _ if skills => lines.skills.position(&mut text, &fonts),
            _ => {}
        }
    }
    if layers.input_screen("chdetails_stats").is_some() {
        let mut stat = |key, mut row: Stat| {
            row.label = label(key).to_owned();
            lines.stats.push(row);
        };
        let current = party.current_attributes(&save, party.active, now);
        let gear = c.gear_bonuses();
        for (i, key) in [Might, Intellect, Personality, Endurance, Speed, Accuracy, Luck]
            .into_iter()
            .enumerate()
        {
            stat(key, Stat::compared(current[i], m.base_attrs[i].into()));
        }
        stat(HitPoints, Stat::compared(m.hp.into(), m.max_hp.into()));
        stat(SpellPoints, Stat::compared(m.sp.into(), m.max_sp.into()));
        let level = i32::from(m.level) + i32::from(c.level_bonus()) + i32::from(gear.level);
        stat(Level, Stat::compared(level, m.level.into()));
        let ready = m.experience >= crate::mm6::game::events::houses::required_xp(m.level);
        stat(
            Experience,
            Stat {
                color: if ready { "#00ff00" } else { "white" },
                ..Stat::plain(m.experience.to_string())
            },
        );
        stat(SkillPoints, Stat::plain(m.skill_points.to_string()));
        let spell = data
            .spells_table
            .as_ref()
            .and_then(|db| db.get(c.ready_spell() as u16))
            .map_or(label(NoneKnown), |s| s.name.as_str());
        stat(QuickSpell, Stat::plain(spell.into()));
        for (i, key) in [Fire, Electricity, Cold, Poison, Magic].into_iter().enumerate() {
            let base = i32::from(m.resistances[i]);
            let current = base
                + i32::from(m.resistance_bonuses[i])
                + i32::from(gear.resistances[i])
                + i32::from(
                    save.party
                        .buff(PartyBuff::PROTECTIONS[i], now)
                        .map_or(0, |buff| buff.power),
                );
            stat(key, Stat::compared(current, base));
        }
        stat(
            Condition,
            Stat {
                color: condition_color(m.conditions),
                ..Stat::plain(data.text.condition(m.conditions).into())
            },
        );
        let year = clock.calendar_date().0 as i32;
        let age = year.saturating_sub(c.birth_year);
        let actual = c
            .evt_bonus(openmm_data::enums::EvtVariable::AGE_BONUS, year)
            .unwrap_or(age);
        stat(Age, Stat::compared(actual, age));
        if let (Some(items), Some(growth)) = (&data.items_table, &data.growth) {
            let skills = save.party.combat_skills(&save.npcs);
            let combat = c.empowered(now);
            stat(
                ArmorClass,
                Stat::compared(
                    combat.armor_class(items, growth, skills).into(),
                    c.armor_class(items, growth, Default::default()).into(),
                ),
            );
            for (key, ranged) in [(Attack, false), (Shoot, true)] {
                stat(
                    key,
                    Stat::plain(format!("{:+}", combat.attack_bonus(items, growth, skills, ranged))),
                );
                stat(
                    Damage,
                    Stat::plain(match combat.damage_range(items, growth, skills, ranged) {
                        None => "N/A".into(),
                        Some((lo, hi)) if lo == hi => lo.to_string(),
                        Some((lo, hi)) => format!("{lo} - {hi}"),
                    }),
                );
            }
        }
        let spell = &mut lines.stats[12];
        spell.label = format!("{}: {}", spell.label, spell.value);
        lines.stats[18].label.push(':');
        for mut text in &mut texts {
            if text.source == "sheet.value_18" {
                let prefix = (fonts.measure(&lines.stats[18].label, "arrus") + 6).min(135) as f32;
                text.bounds.0 = 26. + prefix;
                text.bounds.2 = 226. - prefix;
            } else if let Some(i @ (9 | 13..=17 | 19)) = text
                .source
                .strip_prefix("sheet.base_")
                .and_then(|s| s.parse::<usize>().ok())
            {
                // Age, level and resistances start at a tab. Their suffix follows the current value.
                let start = if matches!(i, 9 | 19) { 373. } else { 383. };
                text.bounds.0 = start + (fonts.measure(&lines.stats[i].value, "arrus") as f32).min(26.);
                text.bounds.2 = 458. - text.bounds.0;
            }
        }
    }
    if awards && let Some(table) = &data.awards_table {
        lines.awards = table
            .awards
            .iter()
            .filter(|a| c.has_award(a.id) && !a.text.is_empty())
            .map(|a| save.party.award_text(a))
            .collect();
    }
    if scroll.0 != party.active || !awards {
        *scroll = (party.active, 0)
    }
    const ROWS: usize = 15;
    scroll.1 = scroll
        .1
        .saturating_add_signed(delta)
        .min(lines.awards.len().saturating_sub(ROWS));
    lines.offset = scroll.1;
    registry.register(Box::new(lines));
}

#[test]
#[ignore = "requires installed MM6 skill labels"]
fn character_sheet_groups_follow_learned_order_and_fit_the_frame() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let text = &assets.data().text;
    let mut ranks = [0; 31];
    for slot in [1, 8, 10, 16] {
        ranks[slot] = 1;
    }
    let skills = Skills::new(text, &ranks, 0, None);
    assert_eq!(skills.counts, [1, 2, 1, 0]);
    assert_eq!((skills.header_y(2), skills.header_y(3)), (89., 103.));
    let lines = Lines { skills, ..default() };
    assert_eq!(lines.resolve("empty_3").as_deref(), Some("None"));
    assert_eq!(lines.resolve("skill_3").as_deref(), Some("Spirit Magic"));
    let full = Skills::new(text, &[1; 31], 0, None);
    for row in &full.rows {
        let bottom = full.header_y(row.group) + full.spacing(row.group) * (row.line + 1) as f32 + 17.;
        assert!(bottom <= 313., "{}", row.name);
    }
}

#[test]
fn skill_sheet_uses_the_next_price_and_masks_mastery() {
    for rank in [3, 0x43, 0x83] {
        assert_eq!(skill_ink(rank, 3, false), "white");
        assert_eq!(skill_ink(rank, 3, true), "#ff0000");
        assert_eq!(skill_ink(rank, 4, false), "#00afff");
        assert_eq!(skill_ink(rank, 4, true), "#00ff00");
    }
}

#[test]
fn stat_comparison_colors_only_the_current_value() {
    for (current, base, ink) in [
        (0, 0, "white"),
        (1, 0, "#00ff00"),
        (25, 100, "#ff0000"),
        (26, 100, "#ffff64"),
        (-1, 0, "#ff0000"),
    ] {
        let stat = Stat::compared(current, base);
        assert_eq!(stat.color, ink);
        assert_eq!(stat.base, format!(" / {base}"));
    }
    assert_eq!(condition_color(0), "white");
    assert_eq!(condition_color(1 | 1 << 14), "#ff2300");
}

#[test]
#[ignore = "installed MM6 fonts, skill labels and new-game template"]
fn skill_sheet_colors_follow_focus_and_remaining_points() {
    use crate::mm6::{
        game::{save::slots::new_game_template, state::GameTime, ui::UiState},
        screens::{elements, gamepad::Focus, interaction::resolve_buttons, load_screen, runtime::ScreenLayer},
    };
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut party = Party::default();
    let active = party.active;
    let member = &mut party.members[active];
    member.skills.fill(0);
    member.skills[1] = 0x43;
    member.skills[8] = 1;
    member.skill_points = 4;
    let mut app = App::new();
    let mut layers = ScreenLayers::default();
    let mut images = Assets::default();
    let mut ui = Default::default();
    for id in ["chdetails", "chdetails_skills"] {
        let screen = load_screen(id).unwrap();
        if id == "chdetails_skills" {
            for (index, el) in screen.elements.iter().enumerate() {
                elements::spawn_runtime_element(
                    &mut app.world_mut().commands(),
                    &mut ui,
                    &assets,
                    &mut images,
                    &default(),
                    el,
                    index,
                    id,
                    &ScreenLayer(id.into()),
                    &mut Assets::default(),
                );
            }
        }
        layers.order.push(id.into());
        layers.screens.insert(id.into(), screen);
    }
    app.world_mut().flush();
    app.world_mut().spawn((Window::default(), bevy::window::PrimaryWindow));
    app.insert_resource(GameFonts::load(&assets))
        .insert_resource(assets)
        .insert_resource(images)
        .insert_resource(ActiveSave::from_file(new_game_template()).unwrap())
        .insert_resource(party)
        .insert_resource(layers)
        .init_resource::<GameTime>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<PropertyRegistry>()
        .init_resource::<Focus>()
        .init_resource::<UiState>()
        .add_message::<ScrollAwards>()
        .add_systems(Update, (resolve_buttons, update, elements::text_update).chain());
    app.update();
    let world = app.world_mut();
    let mut nodes = world.query::<(Entity, &RuntimeElement)>();
    let mut get = |id: &str| nodes.iter(world).find(|(_, e)| e.element_id == id).unwrap().0;
    let target = get("skill_0");
    let labels = [get("name_0"), get("mastery_0"), get("rank_0")];
    assert_eq!(world.get::<Visibility>(get("skill_2")), Some(&Visibility::Hidden));
    assert_eq!(world.get::<Node>(target).unwrap().left, percent(24. * 100. / 640.));
    assert_eq!(
        world.get::<Node>(get("skill_1")).unwrap().left,
        percent(246. * 100. / 640.)
    );
    let colors = |app: &App| labels.map(|id| app.world().get::<RuntimeText>(id).unwrap().last_color);
    assert_eq!(colors(&app), [[0, 175, 255, 255]; 3]);
    app.world_mut().resource_mut::<Focus>().target = Some(target);
    app.update();
    assert_eq!(colors(&app), [[0, 255, 0, 255]; 3]);
    app.world_mut().resource_mut::<Party>().members[active].skill_points = 3;
    app.update();
    assert_eq!(colors(&app), [[255, 0, 0, 255]; 3]);
    app.world_mut().resource_mut::<Focus>().target = None;
    app.update();
    assert_eq!(colors(&app), [[255; 4], [255, 255, 155, 255], [255; 4]]);
}
