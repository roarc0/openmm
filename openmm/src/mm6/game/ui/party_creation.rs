//! Party creation UI state — controls the "makeme" character creation screen.
//!
//! The actual character data lives in [`Party`] — this module only holds
//! transient UI state: which member is selected, which attribute is highlighted,
//! and how many bonus points remain to allocate.
//!
//! Exposes property bindings `member0`–`char3` via [`PropertySource`] so RON
//! screens can display portrait, class, attributes, etc.

use bevy::ecs::message::MessageReader;
use bevy::prelude::*;
use openmm_data::save::inventory::starting::CREATION_POINTS;
use std::sync::Arc;

use crate::mm6::game::player::party::Party;
use crate::mm6::game::player::party::creation;
use crate::mm6::game::player::party::member::{Attribute, Class, PartyMember};
use crate::mm6::game::player::party::portrait::PortraitId;
use crate::mm6::screens::PropertySource;
use crate::mm6::screens::runtime::RuntimeElement;
use crate::mm6::screens::runtime::ScreenLayers;

/// Transient UI state for party creation. Does NOT hold character data — that's in `Party`.
#[derive(Resource)]
pub struct PartyCreationState {
    /// Which party member (0–3) is currently focused for attribute allocation.
    pub active_member: usize,
    editing: Option<String>,
    message: String,
    /// Currently highlighted attribute for the active member.
    pub selected_attribute: Attribute,
    named: [bool; 4],
    message_until: f64,
    /// Remaining bonus points shared across all members.
    pub bonus_points: i16,
    /// Chosen optional skills per member (index into class_available_skills, or None).
    pub chosen_skills: [[Option<usize>; 2]; 4],
}

impl Default for PartyCreationState {
    fn default() -> Self {
        Self {
            active_member: 0,
            editing: None,
            message: String::new(),
            selected_attribute: Attribute::default(),
            named: [false; 4],
            message_until: 0.,
            bonus_points: CREATION_POINTS.into(),
            chosen_skills: [[None; 2]; 4],
        }
    }
}

/// Sentinel index for the "active" member property source alias.
const ACTIVE_SOURCE_INDEX: usize = 99;

// ── PropertySource: expose Party data to RON screens ────────────────────────

/// Bridges a single party member's data to the screen property system.
struct PartyMemberSource {
    index: usize,
    member: PartyMember,
    selected_attribute: Attribute,
    class_base_attrs: [i16; 7],
    skill_names: Arc<[String]>,
    /// Which optional skill slots have been filled (indices into class_available_skills).
    chosen_skills: [Option<usize>; 2],
}

impl PartyMemberSource {
    /// Color for a attribute label: green if above base, red if below, white if equal.
    fn attribute_label_color(&self, attribute: Attribute) -> &'static str {
        let idx = attribute.attr_index();
        attribute_value_color(self.member.base_attrs[idx], self.class_base_attrs[idx])
    }

    /// Color for a attribute value: green if above base, red if below, white if equal.
    fn attribute_value_color(&self, attribute: Attribute) -> &'static str {
        let idx = attribute.attr_index();
        attribute_value_color(self.member.base_attrs[idx], self.class_base_attrs[idx])
    }

    fn selected_class_color(&self, class: Class) -> &'static str {
        if self.member.class.base_class() == class.base_class() {
            "cyan"
        } else {
            "white"
        }
    }
}

impl PropertySource for PartyMemberSource {
    fn source_name(&self) -> &str {
        match self.index {
            0 => "member0",
            1 => "member1",
            2 => "member2",
            3 => "member3",
            ACTIVE_SOURCE_INDEX => "active",
            _ => "member0",
        }
    }

    fn resolve(&self, path: &str) -> Option<String> {
        let m = &self.member;
        match path {
            "portrait" => Some(m.portrait.creation_texture().to_string()),
            "face" => Some(m.portrait.status_texture(m.expression, m.conditions)),
            "class" => Some(m.class.name().to_string()),
            "class_icon" => Some(m.class.icon().to_string()),
            "class_color_knight" => Some(self.selected_class_color(Class::Knight(0)).to_string()),
            "class_color_paladin" => Some(self.selected_class_color(Class::Paladin(0)).to_string()),
            "class_color_archer" => Some(self.selected_class_color(Class::Archer(0)).to_string()),
            "class_color_cleric" => Some(self.selected_class_color(Class::Cleric(0)).to_string()),
            "class_color_druid" => Some(self.selected_class_color(Class::Druid(0)).to_string()),
            "class_color_sorcerer" => Some(self.selected_class_color(Class::Sorcerer(0)).to_string()),
            "gender" => Some(if m.portrait.is_male() { "male" } else { "female" }.to_string()),
            "selected_attribute" => Some(self.selected_attribute.name().to_string()),
            "attribute_color_might" => Some(self.attribute_label_color(Attribute::Might).to_string()),
            "attribute_color_intellect" => Some(self.attribute_label_color(Attribute::Intellect).to_string()),
            "attribute_color_personality" => Some(self.attribute_label_color(Attribute::Personality).to_string()),
            "attribute_color_endurance" => Some(self.attribute_label_color(Attribute::Endurance).to_string()),
            "attribute_color_accuracy" => Some(self.attribute_label_color(Attribute::Accuracy).to_string()),
            "attribute_color_speed" => Some(self.attribute_label_color(Attribute::Speed).to_string()),
            "attribute_color_luck" => Some(self.attribute_label_color(Attribute::Luck).to_string()),
            "val_color_might" => Some(self.attribute_value_color(Attribute::Might).to_string()),
            "val_color_intellect" => Some(self.attribute_value_color(Attribute::Intellect).to_string()),
            "val_color_personality" => Some(self.attribute_value_color(Attribute::Personality).to_string()),
            "val_color_endurance" => Some(self.attribute_value_color(Attribute::Endurance).to_string()),
            "val_color_accuracy" => Some(self.attribute_value_color(Attribute::Accuracy).to_string()),
            "val_color_speed" => Some(self.attribute_value_color(Attribute::Speed).to_string()),
            "val_color_luck" => Some(self.attribute_value_color(Attribute::Luck).to_string()),
            "name" => Some(m.name.clone()),
            "might" => Some(m.base_attrs[0].to_string()),
            "intellect" => Some(m.base_attrs[1].to_string()),
            "personality" => Some(m.base_attrs[2].to_string()),
            "endurance" => Some(m.base_attrs[3].to_string()),
            "speed" => Some(m.base_attrs[4].to_string()),
            "accuracy" => Some(m.base_attrs[5].to_string()),
            "luck" => Some(m.base_attrs[6].to_string()),
            // Fixed starting skills (slots 0-1)
            "skill_0" | "skill_1" => {
                let idx: usize = path[6..].parse().ok()?;
                let skills = creation::class_starting_skills(m.class);
                Some(
                    skills
                        .get(idx)
                        .map(|s| self.skill_names[*s as usize].clone())
                        .unwrap_or_else(|| "None".to_string()),
                )
            }
            // Chosen optional skills (slots 2-3)
            "skill_2" | "skill_3" => {
                let slot: usize = path[6..].parse::<usize>().ok()? - 2;
                let avail = creation::class_available_skills(m.class);
                match self.chosen_skills[slot] {
                    Some(ai) => Some(
                        avail
                            .get(ai)
                            .map(|s| self.skill_names[*s as usize].clone())
                            .unwrap_or_else(|| "None".to_string()),
                    ),
                    None => Some("None".to_string()),
                }
            }
            // Colors for skill slots: fixed=white, chosen=green, empty=white
            "skill_0_color" | "skill_1_color" => Some("white".to_string()),
            "skill_2_color" => Some(
                if self.chosen_skills[0].is_some() {
                    "green"
                } else {
                    "cyan"
                }
                .to_string(),
            ),
            "skill_3_color" => Some(
                if self.chosen_skills[1].is_some() {
                    "green"
                } else {
                    "cyan"
                }
                .to_string(),
            ),
            // Available skills for the active member's class (9 slots)
            "av_skill_0" | "av_skill_1" | "av_skill_2" | "av_skill_3" | "av_skill_4" | "av_skill_5" | "av_skill_6"
            | "av_skill_7" | "av_skill_8" => {
                let idx: usize = path[9..].parse().ok()?;
                let avail = creation::class_available_skills(m.class);
                // The available grid abbreviates multi-word labels like
                // "Body Building" and "Disarm Trap" to the first word.
                let name = &self.skill_names[*avail.get(idx)? as usize];
                Some(name.split_whitespace().next().unwrap_or_default().to_owned())
            }
            // Color for available skill: cyan if already chosen, white otherwise
            "av_skill_0_color" | "av_skill_1_color" | "av_skill_2_color" | "av_skill_3_color" | "av_skill_4_color"
            | "av_skill_5_color" | "av_skill_6_color" | "av_skill_7_color" | "av_skill_8_color" => {
                let idx: usize = path[9..path.len() - 6].parse().ok()?;
                let is_chosen = self.chosen_skills.contains(&Some(idx));
                Some(if is_chosen { "cyan" } else { "white" }.to_string())
            }
            _ => None,
        }
    }
}

/// Property source for global creation state (bonus points, etc.).
struct CreationSource {
    message: String,
    bonus_points: i16,
}

impl PropertySource for CreationSource {
    fn source_name(&self) -> &str {
        "creation"
    }

    fn resolve(&self, path: &str) -> Option<String> {
        match path {
            "message" => Some(self.message.clone()),
            "bonus_points" => Some(self.bonus_points.to_string()),
            _ => None,
        }
    }
}

/// System: sync party member data into the PropertyRegistry when Party or creation state changes.
pub fn update_party_creation_registry(
    state: Res<State<crate::mm6::GameState>>,
    party: Res<Party>,
    creation_state: Res<PartyCreationState>,
    assets: Res<crate::mm6::assets::GameAssets>,
    mut labels: Local<Option<Arc<[String]>>>,
    mut registry: ResMut<crate::mm6::screens::PropertyRegistry>,
) {
    if !state.is_changed() && !party.is_changed() && !creation_state.is_changed() {
        return;
    }
    let names = labels.get_or_insert_with(|| {
        (0..crate::mm6::game::player::party::member::SKILL_COUNT)
            .map(|i| assets.data().text.skill_name(i).unwrap_or_default().to_owned())
            .collect()
    });
    for (i, member) in party.members.iter().enumerate() {
        let mut member = member.clone();
        if i == creation_state.active_member
            && let Some(draft) = &creation_state.editing
        {
            member.name = format!("{draft}_");
        }
        registry.register(Box::new(PartyMemberSource {
            skill_names: Arc::clone(names),
            index: i,
            class_base_attrs: creation::class_base_attrs(member.class),
            member,
            selected_attribute: creation_state.selected_attribute,
            chosen_skills: creation_state.chosen_skills[i],
        }));
    }
    // Register "active" as alias for the currently selected member.
    let active = if *state.get() == crate::mm6::GameState::Game {
        party.active
    } else {
        creation_state.active_member
    };
    let active_member = &party.members[active];
    registry.register(Box::new(PartyMemberSource {
        skill_names: Arc::clone(names),
        index: ACTIVE_SOURCE_INDEX,
        class_base_attrs: creation::class_base_attrs(active_member.class),
        member: active_member.clone(),
        selected_attribute: creation_state.selected_attribute,
        chosen_skills: creation_state.chosen_skills[active],
    }));
    // Register global creation state.
    registry.register(Box::new(CreationSource {
        bonus_points: creation_state.bonus_points,
        message: creation_state.message.clone(),
    }));
}

/// Move the attribute selector arrows to the selected attribute row for the active member.
pub fn sync_creation_arrows(creation_state: Res<PartyCreationState>, mut query: Query<(&RuntimeElement, &mut Node)>) {
    if !creation_state.is_changed() {
        return;
    }
    let active = creation_state.active_member;
    let y = match creation_state.selected_attribute {
        Attribute::Might => 161.0,
        Attribute::Intellect => 177.0,
        Attribute::Personality => 193.0,
        Attribute::Endurance => 209.0,
        Attribute::Accuracy => 225.0,
        Attribute::Speed => 241.0,
        Attribute::Luck => 257.0,
    };

    const CHAR_COL_WIDTH: f32 = 158.0;
    for (elem, mut node) in &mut query {
        if elem.element_id == "icons/ARROWL0" {
            let xorig = 10.0;
            node.top = Val::Percent(y / crate::mm6::screens::REF_H * 100.0);
            node.left = Val::Percent((xorig + active as f32 * CHAR_COL_WIDTH) / crate::mm6::screens::REF_W * 100.0);
        } else if elem.element_id == "icons/ARROWR0" {
            let xorig = 139.0;
            node.top = Val::Percent(y / crate::mm6::screens::REF_H * 100.0);
            node.left = Val::Percent((xorig + active as f32 * CHAR_COL_WIDTH) / crate::mm6::screens::REF_W * 100.0);
        }
    }
}

// ── Party mutation helpers (called from interaction.rs action handlers) ──────

/// Keep explicitly typed names when changing faces.
fn cycle_member_portrait(
    party: &mut Party,
    member_idx: usize,
    delta: i32,
    names: Option<&openmm_data::assets::NpcNamePools>,
) {
    let all = PortraitId::ALL;
    let current = all
        .iter()
        .position(|&p| p == party.members[member_idx].portrait)
        .unwrap_or(0);
    let next = (current as i32 + delta).rem_euclid(all.len() as i32) as usize;
    party.members[member_idx].portrait = all[next];
    if let Some(names) = names {
        let pool = if all[next].is_male() {
            &names.male
        } else {
            &names.female
        };
        if !pool.is_empty()
            && let Some(name) = pool.get(creation::SplitMix64::seeded().index(pool.len()))
        {
            party.members[member_idx].name.clone_from(name);
        }
    }
}

/// Set the class for a party member (resets base attrs to class defaults).
pub fn set_member_class(party: &mut Party, member_idx: usize, class: Class) {
    party.members[member_idx].class = class;
    party.members[member_idx].base_attrs = creation::class_base_attrs(class);
}

/// Maximum value a attribute can reach during character creation.
pub const STAT_MAX: i16 = 25;
/// Maximum points a attribute can be reduced below its class base.
pub const STAT_MIN_DEFICIT: i16 = 2;

#[test]
fn creation_uses_class_base_and_cap_colors() {
    assert_eq!(attribute_value_color(9, 10), "#ff2300");
    assert_eq!(attribute_value_color(10, 10), "white");
    assert_eq!(attribute_value_color(11, 10), "#00ff00");
    assert_eq!(attribute_value_color(STAT_MAX, STAT_MAX), "#00ff00");
}

/// Determine the color for an attribute value relative to its class base.
/// Green = above base, red = below base, white = at base.
pub fn attribute_value_color(current: i16, class_base: i16) -> &'static str {
    if current < class_base {
        "#ff2300"
    } else if current > class_base || current == STAT_MAX {
        "#00ff00"
    } else {
        "white"
    }
}

// ── Screen-specific action handler ───��──────────────────────────────────────

fn parse_member_index(object: &str) -> Option<usize> {
    match object {
        "member0" => Some(0),
        "member1" => Some(1),
        "member2" => Some(2),
        "member3" => Some(3),
        _ => None,
    }
}

#[derive(Message, Debug, Clone, Copy, PartialEq)]
pub(crate) enum CreationAction {
    Begin,
    Name(usize),
    Portrait(usize, i32),
    Class(Class),
    Member(usize),
    Attribute(Attribute, Option<usize>),
    Adjust(i16),
    Skill(usize),
    Remove(usize, usize),
    Confirm,
}

impl CreationAction {
    /// Reference coordinates for the creation controls. The stat buttons
    /// share boundaries, so give each displayed line one unambiguous target.
    pub(crate) fn hit_box(self) -> Option<[usize; 4]> {
        Some(match self {
            Self::Member(i) => [5 + 158 * i, 21, 153, 365],
            Self::Name(i) => [8 + 158 * i, 120, 145, 25],
            Self::Portrait(i, delta) => [86 + 158 * i + if delta == 1 { 32 } else { 0 }, 31, 32, 16],
            Self::Attribute(stat, Some(i)) => {
                let row = ATTRIBUTES.iter().position(|a| *a == stat)?;
                [23 + 158 * i, 162 + 16 * row, 120, if row == 6 { 20 } else { 16 }]
            }
            Self::Remove(i, slot) => [8 + 158 * i, 340 + 16 * slot, 150, 16],
            Self::Adjust(1) => [580, 392, 22, 35],
            Self::Adjust(-1) => [482, 392, 20, 35],
            Self::Class(class) => {
                let k = class.id() as usize / 3;
                [60 + 80 * (k / 3), 417 + 16 * (k % 3), 70, 16]
            }
            Self::Skill(i) => [230 + 80 * (i % 3), 417 + 16 * (i / 3), 80, 16],
            _ => return None,
        })
    }

    pub(crate) fn parse(s: &str) -> Option<Self> {
        use crate::mm6::screens::scripting::{parse_string_arg as arg, parse_string_int_args as pair};
        match s {
            "BeginCreation()" => return Some(Self::Begin),
            "ConfirmCreation()" => return Some(Self::Confirm),
            "IncrementAttribute()" => return Some(Self::Adjust(1)),
            "DecrementAttribute()" => return Some(Self::Adjust(-1)),
            _ => {}
        }
        if let Some(name) = arg(s, "EditName") {
            return Some(Self::Name(parse_member_index(name)?));
        }
        if let Some(name) = arg(s, "SelectMember") {
            return Some(Self::Member(parse_member_index(name)?));
        }
        if let Some(class) = arg(s, "SelectClass") {
            return Class::from_name(class).filter(|c| c.tier() == 0).map(Self::Class);
        }
        if let Some((name, n)) = pair(s, "CyclePortrait") {
            return Some(Self::Portrait(
                parse_member_index(name)?,
                n.rem_euclid(PortraitId::ALL.len() as i32),
            ));
        }
        if let Some((name, i)) = pair(s, "SelectAttribute") {
            return (0..4)
                .contains(&i)
                .then_some(Self::Attribute(Attribute::from_name(name)?, Some(i as usize)));
        }
        if let Some(name) = arg(s, "SelectAttribute") {
            return Some(Self::Attribute(Attribute::from_name(name)?, None));
        }
        if let Some((name, i)) = pair(s, "RemoveChosenSkill") {
            if !(2..=3).contains(&i) {
                return None;
            }
            return Some(Self::Remove(parse_member_index(name)?, (i - 2) as usize));
        }
        arg(s, "SelectAvailableSkill")?.parse().ok().map(Self::Skill)
    }
}

pub(crate) const ATTRIBUTES: [Attribute; 7] = [
    Attribute::Might,
    Attribute::Intellect,
    Attribute::Personality,
    Attribute::Endurance,
    Attribute::Accuracy,
    Attribute::Speed,
    Attribute::Luck,
];

impl PartyCreationState {
    fn finish_name(&mut self, party: &mut Party) {
        if let Some(name) = self.editing.take()
            && !name.trim().is_empty()
        {
            self.named[self.active_member] = true;
            party.members[self.active_member].name = name.trim().to_owned();
        }
    }

    pub(crate) fn editing_name(&self) -> bool {
        self.editing.is_some()
    }

    fn change_class(&mut self, party: &mut Party, class: Class) {
        let index = self.active_member;
        let member = &party.members[index];
        let base = creation::class_base_attrs(member.class);
        let spent: i16 = member.base_attrs.iter().zip(base).map(|(a, b)| a - b).sum();
        // A reset can put the pool in debt if another member used refunded points.
        self.bonus_points += spent;
        self.chosen_skills[index] = [None; 2];
        set_member_class(party, index, class);
    }

    fn adjust(&mut self, party: &mut Party, delta: i16) -> bool {
        let index = self.active_member;
        let attr = self.selected_attribute.attr_index();
        let member = &mut party.members[index];
        let base = creation::class_base_attrs(member.class)[attr];
        let next = member.base_attrs[attr] + delta;
        if (base - STAT_MIN_DEFICIT..=STAT_MAX).contains(&next) && (delta < 0 || self.bonus_points >= delta) {
            self.bonus_points -= delta;
            member.base_attrs[attr] = next;
            return true;
        }
        false
    }

    fn navigate(&mut self, key: KeyCode) {
        let row = ATTRIBUTES.iter().position(|a| *a == self.selected_attribute).unwrap();
        let pos = self.active_member * 7 + row;
        let next = match key {
            KeyCode::ArrowLeft if self.active_member > 0 => pos - 7,
            KeyCode::ArrowRight if self.active_member < 3 => pos + 7,
            KeyCode::ArrowUp => (pos + 27) % 28,
            KeyCode::ArrowDown => (pos + 1) % 28,
            _ => return,
        };
        self.active_member = next / 7;
        self.selected_attribute = ATTRIBUTES[next % 7];
    }

    fn apply_to(&self, party: &Party, data: &mut openmm_data::save::party::SaveParty) -> Result<(), &'static str> {
        if self.bonus_points != 0 {
            return Err("Unspent bonus points");
        }
        for ((target, m), picks) in data.characters.iter_mut().zip(&party.members).zip(self.chosen_skills) {
            let available = creation::class_available_skills(m.class);
            let [Some(a), Some(b)] = picks else {
                return Err("Missing skills");
            };
            if a == b || a >= available.len() || b >= available.len() {
                return Err("Invalid skill selection");
            }
            target.name = m.name.clone();
            target.class = m.class.id();
            target.face = PortraitId::ALL
                .iter()
                .position(|&p| p == m.portrait)
                .ok_or("Unknown portrait")? as u8;
            target.sex = u8::from(!m.portrait.is_male());
            target.reset_progression();
            target.level = 1;
            target.base_stats = m.base_attrs;
            target.skills.fill(0);
            for &skill in creation::class_starting_skills(m.class)
                .iter()
                .chain([&available[a], &available[b]])
            {
                target.skills[skill as usize] = 1;
            }
            target.initialize_spells();
        }
        Ok(())
    }
}

fn point_key(
    keys: &ButtonInput<KeyCode>,
    now: f64,
    held: Option<(KeyCode, f64)>,
    repeat: &mut Option<(KeyCode, f64)>,
) -> Option<CreationAction> {
    let fresh = [
        KeyCode::Equal,
        KeyCode::NumpadAdd,
        KeyCode::Minus,
        KeyCode::NumpadSubtract,
    ]
    .into_iter()
    .find(|&key| keys.just_pressed(key));
    let key = if let Some(key) = fresh {
        *repeat = Some((key, now + 0.35));
        key
    } else {
        let (key, due) = held.filter(|(key, _)| keys.pressed(*key))?;
        if now < due {
            *repeat = held;
            return None;
        }
        *repeat = Some((key, now + 0.075));
        key
    };
    Some(CreationAction::Adjust(
        if matches!(key, KeyCode::Equal | KeyCode::NumpadAdd) {
            1
        } else {
            -1
        },
    ))
}

pub(crate) fn handle_creation_actions(
    time: Res<Time>,
    mut repeat: Local<Option<(KeyCode, f64)>>,
    pads: Query<&Gamepad>,
    console: Option<Res<crate::mm6::screens::debug::console::ConsoleState>>,
    mut commands: Commands,
    mut events: MessageReader<CreationAction>,
    mut cs: ResMut<PartyCreationState>,
    mut party: ResMut<Party>,
    layers: Res<ScreenLayers>,
    assets: Res<crate::mm6::assets::GameAssets>,
    sound_manager: Option<Res<crate::mm6::game::sound::SoundManager>>,
    mut sound_writer: Option<bevy::ecs::message::MessageWriter<crate::mm6::game::sound::effects::PlayUiSoundEvent>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut keyboard: MessageReader<bevy::input::keyboard::KeyboardInput>,
) {
    let mut held = repeat.take();
    if layers.input_screen("makeme").is_none() {
        events.clear();
        keyboard.clear();
        if cs.editing.is_some() {
            cs.editing = None;
        }
        return;
    }
    if console.is_some_and(|c| c.open) {
        keyboard.clear();
        events.clear();
        return;
    }
    if cs.editing.is_some() {
        if pads.iter().any(|pad| pad.just_pressed(GamepadButton::East)) {
            cs.editing = None;
        } else if pads.iter().any(|pad| pad.just_pressed(GamepadButton::South)) {
            cs.finish_name(party.as_mut());
        }
        for key in keyboard.read().filter(|k| k.state.is_pressed()) {
            let Some(name) = cs.editing.as_mut() else { break };
            match key.key_code {
                KeyCode::Escape => cs.editing = None,
                KeyCode::Enter | KeyCode::NumpadEnter => {
                    cs.finish_name(party.as_mut());
                }
                KeyCode::Backspace => {
                    name.pop();
                }
                _ => {
                    if let Some(chars) = &key.text {
                        const MAX_NAME_BYTES: usize = 15;
                        for c in chars.chars().filter(|c| c.is_ascii_graphic() || *c == ' ') {
                            if name.len() < MAX_NAME_BYTES {
                                name.push(c);
                            }
                        }
                    }
                }
            }
        }
        events.clear();
        return;
    }
    keyboard.clear();
    let now = time.elapsed_secs_f64();
    if !cs.message.is_empty() && now >= cs.message_until {
        cs.message.clear();
    }
    for key in [
        KeyCode::ArrowLeft,
        KeyCode::ArrowRight,
        KeyCode::ArrowUp,
        KeyCode::ArrowDown,
    ] {
        if keys.just_pressed(key) {
            cs.navigate(key);
            held = None;
        }
    }
    // A held key must never spill into a new character, class or name field.
    let adjust = if events.is_empty() {
        point_key(&keys, now, held, &mut repeat)
    } else {
        None
    };
    for action in events.read().copied().chain(adjust) {
        use CreationAction::*;
        if let Adjust(delta) = action
            && !cs.adjust(&mut party, delta)
        {
            *repeat = None;
            continue;
        }
        let cue = match action {
            Adjust(1) => Some(23),
            Adjust(-1) => Some(20),
            Skill(_) | Remove(..) => Some(24),
            Class(_) => Some(66),
            Member(i) | Attribute(_, Some(i)) if i != cs.active_member => Some(66),
            _ => None,
        };
        if let Some(sound_id) = cue
            && let Some(w) = &mut sound_writer
        {
            w.write(crate::mm6::game::sound::effects::PlayUiSoundEvent { sound_id });
        }
        match action {
            Begin => {
                *cs = PartyCreationState::default();
                *party = Party::for_creation(&assets.data().text);
            }
            Name(i) => {
                cs.active_member = i;
                cs.editing = Some(String::new());
            }
            Portrait(i, delta) => {
                cs.active_member = i;
                let names = if cs.named[i] {
                    None
                } else {
                    assets.data().name_pool.as_ref()
                };
                cycle_member_portrait(&mut party, i, delta, names);
                play_portrait_sound(&party, i, &sound_manager, &mut sound_writer);
            }
            Class(class) => cs.change_class(&mut party, class),
            Member(i) => cs.active_member = i,
            Attribute(a, i) => {
                let index = i.unwrap_or(cs.active_member);
                cs.active_member = index;
                cs.selected_attribute = a;
            }
            Adjust(_) => {}
            Skill(i) => {
                let active = cs.active_member;
                let available = creation::class_available_skills(party.members[active].class);
                let choices = &mut cs.chosen_skills[active];
                if i < available.len()
                    && !choices.contains(&Some(i))
                    && let Some(slot) = choices.iter_mut().find(|s| s.is_none())
                {
                    *slot = Some(i);
                    choices.sort_by_key(|pick| pick.map_or(usize::MAX, |j| available[j] as usize));
                }
            }
            Remove(i, slot) => {
                cs.active_member = i;
                cs.chosen_skills[i][slot] = None;
                if slot == 0 {
                    cs.chosen_skills[i].swap(0, 1);
                }
            }
            Confirm => {
                use crate::mm6::game::save::ActiveSave;
                let Ok(mut save) = ActiveSave::new_campaign(&assets) else {
                    error!("Cannot read party template");
                    continue;
                };
                if let Err(reason) = cs.apply_to(&party, &mut save.party) {
                    cs.message_until = now + 4.;
                    cs.message = assets
                        .data()
                        .text
                        .get(if cs.bonus_points < 0 {
                            openmm_data::assets::global_text::Label::CreationOverspent
                        } else {
                            openmm_data::assets::global_text::Label::CreationError
                        })
                        .unwrap_or(reason)
                        .to_owned();
                    continue;
                }
                if let Err(reason) = save.finish_creation(&assets, false) {
                    error!("Cannot equip new party: {reason}");
                    cs.message = reason;
                    continue;
                }
                save.start_campaign(&mut commands);
            }
        }
    }
}

fn play_portrait_sound(
    party: &Party,
    index: usize,
    sound_manager: &Option<Res<crate::mm6::game::sound::SoundManager>>,
    sound_writer: &mut Option<bevy::ecs::message::MessageWriter<crate::mm6::game::sound::effects::PlayUiSoundEvent>>,
) {
    use crate::mm6::game::player::party::portrait::VoiceLine;

    let portrait = party.members[index].portrait;
    let Some(sm) = sound_manager.as_deref() else { return };
    if let Some(w) = sound_writer
        && let Some(sound_id) = portrait.voice_by_name(
            VoiceLine::PICK_ME,
            sm,
            creation::SplitMix64::seeded().next_u64() as usize,
        )
    {
        w.write(crate::mm6::game::sound::effects::PlayUiSoundEvent { sound_id });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires installed MM6.exe and GLOBAL.TXT"]
    fn installed_party_creation_defaults() {
        use crate::mm6::{assets::GameAssets, screens::PropertyRegistry};
        let path = std::path::PathBuf::from(openmm_data::get_data_path());
        let exe = openmm_data::utils::find_path_case_insensitive(path.parent().unwrap(), "MM6.exe").unwrap();
        let bytes = std::fs::read(exe).unwrap();
        let assets = GameAssets::new(path).unwrap();
        let party = Party::for_creation(&assets.data().text);
        for (i, member) in party.members.iter().enumerate() {
            assert_eq!(member.class.id(), bytes[[0x85fd8, 0x85fe7, 0x85ff6, 0x86003][i]]);
            assert_eq!(
                member.portrait,
                PortraitId::ALL[usize::from(bytes[[0x8600b, 0x8608e, 0x86114, 0x861ac][i]])]
            );
        }
        for row in 0..6 {
            let class = Class::from_id(3 * row as u8).unwrap();
            let mut stats = creation::class_base_attrs(class);
            stats.swap(4, 5);
            let start = 0xc2668 + row * 7;
            assert_eq!(stats.map(|v| v as u8), bytes[start..start + 7]);
            let codes = &bytes[0xc2694 + row * 31..][..31];
            let skills = |code| {
                codes
                    .iter()
                    .enumerate()
                    .filter_map(move |(i, &v)| (v == code).then_some(i))
                    .collect::<Vec<_>>()
            };
            assert!(
                creation::class_starting_skills(class)
                    .iter()
                    .map(|&s| s as usize)
                    .eq(skills(1))
            );
            let choices = skills(2);
            assert_eq!(choices.len(), 9);
            for (i, &skill) in creation::class_available_skills(class).iter().enumerate() {
                assert_eq!(skill as usize, choices[(i % 3) * 3 + i / 3]);
            }
        }
        let mut app = App::new();
        app.insert_resource(assets)
            .insert_resource(party)
            .insert_resource(State::new(crate::mm6::GameState::Menu))
            .init_resource::<PartyCreationState>()
            .init_resource::<PropertyRegistry>()
            .add_systems(Update, update_party_creation_registry);
        app.update();
        let registry = app.world().resource::<PropertyRegistry>();
        for (path, expected) in [
            ("creation.bonus_points", "50"),
            ("member0.name", "Roderick"),
            ("member0.skill_1", "Spirit Magic"),
            ("member1.accuracy", "14"),
            ("member1.speed", "11"),
            ("member2.skill_1", "Body Magic"),
            ("member3.skill_1", "Fire Magic"),
            ("active.av_skill_8", "Disarm"),
        ] {
            assert_eq!(registry.resolve(path).as_deref(), Some(expected), "{path}");
        }
    }

    #[test]
    fn class_changes_cannot_farm_points_from_reduced_stats() {
        let mut cs = PartyCreationState::default();
        let mut party = Party::default();
        set_member_class(&mut party, 0, Class::Knight(0));
        party.members[0].base_attrs[0] -= 2;
        cs.bonus_points += 2;
        cs.change_class(&mut party, Class::Cleric(0));
        assert_eq!(cs.bonus_points, PartyCreationState::default().bonus_points);
        party.members[0].base_attrs[0] -= 2;
        cs.bonus_points = 0;
        cs.change_class(&mut party, Class::Knight(0));
        assert_eq!(party.members[0].class, Class::Knight(0));
        assert_eq!(cs.bonus_points, -2);
        cs.adjust(&mut party, 1);
        assert_eq!(cs.bonus_points, -2);
        cs.adjust(&mut party, -1);
        assert_eq!(cs.bonus_points, -1);
    }

    #[test]
    fn chosen_party_replaces_template_members() {
        let mut party = Party::default();
        let cs = PartyCreationState {
            bonus_points: 0,
            chosen_skills: [[Some(0), Some(1)]; 4],
            ..default()
        };
        set_member_class(&mut party, 0, Class::Paladin(0));
        party.members[0].name = "Alex".into();
        party.members[0].base_attrs[0] = 21;
        use openmm_data::save::party::{PARTY_BIN_SIZE, SaveParty};
        let mut data = SaveParty::parse(&vec![0; PARTY_BIN_SIZE]);
        data.characters[0].name = "Template".into();
        cs.apply_to(&party, &mut data).unwrap();
        let round_trip = openmm_data::save::party::SaveParty::parse(&data.to_bytes());
        let member = &round_trip.characters[0];
        assert_eq!(
            (member.name.as_str(), member.class, member.base_stats[0]),
            ("Alex", 9, 21)
        );
        assert_eq!(member.skills.iter().filter(|s| **s != 0).count(), 4);
        assert_eq!(member.skills[openmm_data::skills::Skill::SpiritMagic as usize], 1);
    }
}

#[cfg(test)]
pub(crate) fn creation_app() -> App {
    use crate::mm6::{assets::GameAssets, screens::load_screen};
    use bevy::input::keyboard::KeyboardInput;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut layers = ScreenLayers::default();
    layers.order.push("makeme".into());
    layers.screens.insert("makeme".into(), load_screen("makeme").unwrap());
    let mut app = App::new();
    app.insert_resource(assets)
        .insert_resource(layers)
        .init_resource::<PartyCreationState>()
        .init_resource::<Party>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<Time>()
        .add_message::<KeyboardInput>()
        .add_message::<CreationAction>()
        .init_resource::<NextState<crate::mm6::GameState>>()
        .add_systems(Update, handle_creation_actions);
    app
}

#[test]
#[ignore = "requires installed MM6 party data"]
fn installed_creation_controls() {
    use crate::mm6::assets::GameAssets;
    use CreationAction::*;
    let mut app = creation_app();
    let send = |app: &mut App, events: &[CreationAction]| {
        for &e in events {
            app.world_mut().write_message(e);
        }
        app.update();
    };
    send(&mut app, &[Begin, Skill(8), Skill(0), Skill(0), Skill(1)]);
    assert_eq!(
        app.world().resource::<PartyCreationState>().chosen_skills[0],
        [Some(0), Some(8)]
    );
    send(&mut app, &[Member(1), Remove(0, 0)]);
    let cs = app.world().resource::<PartyCreationState>();
    assert_eq!(cs.active_member, 0);
    assert_eq!(cs.chosen_skills[0], [Some(8), None]);
    send(
        &mut app,
        &[
            Adjust(1),
            Class(crate::mm6::game::player::party::member::Class::Paladin(0)),
        ],
    );
    let cs = app.world().resource::<PartyCreationState>();
    assert_eq!(cs.bonus_points, 50);
    assert_eq!(cs.chosen_skills[0], [None; 2]);
    for (key, member, stat) in [
        (KeyCode::ArrowLeft, 0, "might"),
        (KeyCode::ArrowUp, 3, "luck"),
        (KeyCode::ArrowDown, 0, "might"),
        (KeyCode::ArrowDown, 0, "intellect"),
        (KeyCode::ArrowRight, 1, "intellect"),
    ] {
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
        app.update();
        let cs = app.world().resource::<PartyCreationState>();
        assert_eq!((cs.active_member, cs.selected_attribute.name()), (member, stat));
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
    }
    let advance = |app: &mut App, millis| {
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(millis));
        app.update();
    };
    for (key, delta) in [
        (KeyCode::NumpadAdd, 1),
        (KeyCode::Minus, -1),
        (KeyCode::Equal, 1),
        (KeyCode::NumpadSubtract, -1),
    ] {
        let start = app.world().resource::<PartyCreationState>().bonus_points;
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(key);
        app.update();
        advance(&mut app, 340);
        assert_eq!(app.world().resource::<PartyCreationState>().bonus_points, start - delta);
        advance(&mut app, 11);
        advance(&mut app, 76);
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
        advance(&mut app, 100);
        assert_eq!(
            app.world().resource::<PartyCreationState>().bonus_points,
            start - 3 * delta
        );
    }
    send(&mut app, &[Begin]);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Equal);
    app.update();
    send(&mut app, &[Member(1)]);
    advance(&mut app, 450);
    assert_eq!(app.world().resource::<PartyCreationState>().bonus_points, 49);
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().reset_all();
    send(&mut app, &[Member(0)]);
    send(&mut app, &[Adjust(1); 20]);
    assert_eq!(app.world().resource::<PartyCreationState>().bonus_points, 39);
    send(&mut app, &[Adjust(-1); 20]);
    assert_eq!(app.world().resource::<PartyCreationState>().bonus_points, 52);
    send(&mut app, &[Begin, Confirm]);
    assert!(!app.world().resource::<PartyCreationState>().message.is_empty());
    advance(&mut app, 4100);
    assert!(app.world().resource::<PartyCreationState>().message.is_empty());
    for i in 0..4 {
        send(&mut app, &[Member(i), Skill(8), Skill(0)]);
    }
    for (stat, count) in ATTRIBUTES.into_iter().zip([11, 18, 11, 10]) {
        send(&mut app, &[Attribute(stat, Some(0)), Attribute(stat, Some(0))]);
        send(&mut app, &vec![Adjust(1); count]);
    }
    let cs = app.world().resource::<PartyCreationState>();
    let party = app.world().resource::<Party>();
    let assets = app.world().resource::<GameAssets>();
    let mut save = crate::mm6::game::save::ActiveSave::new_campaign(assets).unwrap();
    cs.apply_to(party, &mut save.party).unwrap();
    save.finish_creation(assets, false).unwrap();
    assert_eq!(&save.party.characters[0].base_stats[..4], &[25, 25, 25, 21]);
    for c in &save.party.characters {
        assert_eq!(c.skills.iter().filter(|s| **s != 0).count(), 4);
    }
}
