//! Right-click text comes from the same LOD tables and resolved screen rows as the UI.
use super::{GameAssets, Inspect, REF_H, REF_W, ScreenLayers, Subject};
use crate::mm6::{
    game::{
        player::party::Party,
        save::ActiveSave,
        state::GameTime,
        ui::{HouseProfile, house::Page},
    },
    screens::{
        gamepad::Focus,
        runtime::{RuntimeElement, RuntimeText},
        spellbook,
    },
};
use bevy::{
    prelude::*,
    ui::UiGlobalTransform,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use openmm_data::{
    assets::{StatsTable, house_services::purchase_price},
    save::{
        buffs::{PartyBuff, Personal},
        inventory::equipment::Location,
    },
};

const STATS: [&str; 25] = [
    "Might",
    "Intellect",
    "Personality",
    "Endurance",
    "Speed",
    "Accuracy",
    "Luck",
    "Hit Points",
    "Spell Points",
    "Level",
    "Experience",
    "Skill Points",
    "Quick Spell",
    "Fire",
    "Electricity",
    "Cold",
    "Poison",
    "Magic",
    "Condition",
    "Age",
    "Armor Class",
    "Attack Bonus",
    "Attack Damage",
    "Shoot Bonus",
    "Shoot Damage",
];

#[derive(Default)]
pub(super) struct Help {
    stats: Option<StatsTable>,
    skills: Vec<Subject>,
}

fn clean(s: &str) -> String {
    s.trim()
        .trim_matches('"')
        .replace(['\u{fffd}', '’'], "'")
        .replace('–', "-")
}

impl Help {
    fn load(a: &GameAssets) -> Self {
        let bytes = a.assets().get_decompressed("icons/skilldes.txt").unwrap_or_default();
        let skills = String::from_utf8_lossy(&bytes)
            .lines()
            .skip(1)
            .filter_map(|s| {
                let mut fields = s.split('\t').map(clean);
                let name = fields.next()?;
                let mut lines = vec![fields.next()?];
                for (rank, effect) in ["Normal", "Expert", "Master"].into_iter().zip(fields) {
                    if !effect.is_empty() {
                        lines.push(format!("{rank}   {effect}"));
                    }
                }
                Some(Subject::Help(name, lines))
            })
            .collect();
        Self {
            stats: StatsTable::load(a.assets()).ok(),
            skills,
        }
    }
    fn stat(&self, name: &str) -> Option<Subject> {
        let row = self.stats.as_ref()?.get(name)?;
        Some(Subject::Help(row.name.clone(), vec![clean(&row.description)]))
    }
    fn skill(&self, name: &str) -> Option<Subject> {
        self.skills
            .iter()
            .find(|row| {
                matches!(row,Subject::Help(title,_) if title.eq_ignore_ascii_case(name) ||
            (title=="Disarm Traps" && matches!(name,"Disarm Trap"|"Disarm")))
            })
            .cloned()
    }
}

fn spell(a: &GameAssets, id: usize) -> Option<Subject> {
    let s = a.data().spells_table.as_ref()?.get(id as u16)?;
    let costs = a.data().casting.costs(id)?;
    let mut lines = vec![clean(&s.description)];
    for ((rank, effect), cost) in [
        ("Normal", &s.effect_normal),
        ("Expert", &s.effect_expert),
        ("Master", &s.effect_master),
    ]
    .into_iter()
    .zip(costs)
    {
        lines.push(format!("{rank} ({cost} SP)   {}", clean(effect)));
    }
    Some(Subject::Help(s.name.clone(), lines))
}

fn duration(name: &str, minutes: u64) -> String {
    format!("{name}   {}h {}m", minutes / 60, minutes % 60)
}

fn portrait(a: &GameAssets, save: &ActiveSave, party: &Party, i: usize, now: u64) -> Option<Subject> {
    let member = party.members.get(i)?;
    let c = &save.party.characters[i];
    let text = &a.data().text;
    let spell = a
        .data()
        .spells_table
        .as_ref()
        .and_then(|db| db.get(c.ready_spell() as u16))
        .map_or("None", |s| s.short_name.as_str());
    let mut lines = vec![
        format!("Hit Points:  {} / {}", member.hp, member.max_hp),
        format!("Spell Points:  {} / {}", member.sp, member.max_sp),
        format!("Condition: {}", text.condition(member.conditions)),
        format!("Quick Spell: {spell}"),
    ];
    use Personal::*;
    for (k, name) in [
        (Bless, "Bless"),
        (Heroism, "Heroism"),
        (Haste, "Haste"),
        (Shield, "Shield"),
        (StoneSkin, "Stone Skin"),
    ]
    .into_iter()
    .chain(Personal::STATS.into_iter().zip(STATS))
    {
        if let Some(t) = c.personal_minutes(k, now) {
            lines.push(duration(name, t));
        }
    }
    use PartyBuff::*;
    for (k, name) in [
        (Eye, "Wizard Eye"),
        (Torch, "Torch Light"),
        (Fly, "Fly"),
        (WaterWalk, "Water Walk"),
        (FeatherFall, "Feather Fall"),
        (GuardianAngel, "Guardian Angel"),
        (Fire, "Protection from Fire"),
        (Cold, "Protection from Cold"),
        (Electricity, "Protection from Electricity"),
        (Magic, "Protection from Magic"),
        (Poison, "Protection from Poison"),
    ] {
        if let Some(t) = save.party.buff_minutes(k, now) {
            lines.push(duration(name, t));
        }
    }
    Some(Subject::Member {
        title: text.npc_title(&member.name, member.class.name()),
        face: member.portrait.status_texture(member.expression, member.conditions),
        lines,
    })
}

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Context<'w> {
    assets: Res<'w, GameAssets>,
    layers: Res<'w, ScreenLayers>,
    save: Option<Res<'w, ActiveSave>>,
    party: Option<Res<'w, Party>>,
    house: Option<Res<'w, HouseProfile>>,
    clock: Option<Res<'w, GameTime>>,
    focus: Res<'w, Focus>,
    mouse: Res<'w, ButtonInput<MouseButton>>,
}

impl Context<'_> {
    fn resolve(&self, h: &Help, el: &RuntimeElement, text: &str) -> Option<Subject> {
        let id = el.element_id.as_str();
        let index = |prefix: &str| id.strip_prefix(prefix)?.parse::<usize>().ok();
        let class = |name: &str| {
            let row = self.assets.data().class_table.as_ref()?.get(name)?;
            Some(Subject::Help(row.name.clone(), vec![clean(&row.description)]))
        };
        let party = self.party.as_deref();
        match el.screen_id.as_str() {
            "makeme" => {
                if id.starts_with("skill_") || id.starts_with("av_skill_") {
                    return h.skill(text);
                }
                if let Some((name, _)) = id.split_once('_')
                    && let Some(s) = h.stat(name)
                {
                    return Some(s);
                }
                if let Some(i) = id.strip_prefix("member").and_then(|s| s.strip_suffix(".class_icon")) {
                    return class(party?.members.get(i.parse::<usize>().ok()?)?.class.name());
                }
                class(text).or_else(|| class(id))
            }
            "chdetails_stats" => {
                h.stat(STATS.get(index("stat_").or_else(|| index("value_")).or_else(|| index("base_"))?)?)
            }
            "chdetails_skills" => {
                let p = party?;
                let (i, _, _) = self
                    .assets
                    .data()
                    .text
                    .learned_skills(&p.members[p.active].skills)
                    .nth(index("skill_").or_else(|| index("rank_"))?)?;
                h.skills.get(i).cloned()
            }
            "spellbook" => {
                let c = &self.save.as_ref()?.party.characters[party?.active];
                let slot = index("icon_").or_else(|| index("name_"))?;
                let id = if slot == 0 {
                    c.ready_spell()
                } else {
                    spellbook::spell_id(c, slot)?
                };
                spell(&self.assets, id)
            }
            "ingame" => portrait(
                &self.assets,
                self.save.as_ref()?,
                party?,
                index("member")?,
                self.clock.as_ref()?.total_minutes(),
            ),
            _ => {
                let house = self.house.as_ref()?;
                let save = self.save.as_ref()?;
                match &house.page {
                    Page::Goods { stock, offers, .. } => {
                        let slot = index("stock_")?;
                        let offer = offers.get(slot)?.as_ref()?;
                        let entry = self.assets.data().houses.as_ref()?.houses.get(&house.id)?;
                        let party = party?;
                        let merchant = crate::mm6::game::events::shop::merchant(save, &party.members[party.active]);
                        let price = purchase_price(offer.value, entry.val, merchant);
                        Some(Subject::Shop(
                            save.party.inspect_stock(house.id, *stock, slot)?,
                            format!("Shop price   {price} gold"),
                        ))
                    }
                    Page::Pack { items, recipient, .. } => {
                        let cell = index("pack_cell_")?;
                        let i = save.party.characters[*recipient].pack_item_at(cell)?.cell;
                        let offer = items.get(i)?.as_ref()?;
                        let item = save.party.characters[*recipient].inspect_item(Location::Pack(i))?;
                        match offer.quote {
                            crate::mm6::game::ui::house::Quote::Price(price) => {
                                Some(Subject::Shop(item, format!("Merchant quote   {price} gold")))
                            }
                            _ => Some(Subject::Item(item)),
                        }
                    }
                    _ => None,
                }
            }
        }
    }
}

type HelpTarget = (
    Entity,
    &'static RuntimeElement,
    &'static ComputedNode,
    &'static UiGlobalTransform,
    &'static InheritedVisibility,
    Option<&'static RuntimeText>,
    Option<&'static ZIndex>,
);

pub(super) fn inspect(
    ctx: Context,
    (mut cache, mut used): (Local<Option<Help>>, Local<bool>),
    input: crate::mm6::game::controls::Controls,
    window: Query<(&Window, &CursorOptions), With<PrimaryWindow>>,
    nodes: Query<HelpTarget>,
    mut out: MessageWriter<Inspect>,
) {
    let Ok((win, cursor)) = window.single() else { return };
    // 0x411419 uses the held item on a portrait instead of opening its card.
    if ctx.mouse.just_pressed(MouseButton::Right) {
        *used = ctx.save.as_ref().is_some_and(|s| s.party.cursor_item().is_some());
    }
    let focus = ctx
        .focus
        .target
        .filter(|_| input.held(crate::mm6::game::controls::Action::Inspect));
    let pointer = if focus.is_none() {
        if cursor.grab_mode != CursorGrabMode::None || !ctx.mouse.pressed(MouseButton::Right) {
            return;
        }
        let Some(p) = win.physical_cursor_position() else {
            return;
        };
        p
    } else {
        Vec2::ZERO
    };
    let help = cache.get_or_insert_with(|| Help::load(&ctx.assets));
    let mut best = None;
    for (entity, el, node, tf, visible, text, order) in &nodes {
        if !visible.get() || ctx.layers.input_screen(&el.screen_id).is_none() {
            continue;
        }
        if focus.is_none() && *used && el.screen_id == "ingame" {
            continue;
        }
        if let Some(target) = focus {
            if entity != target {
                continue;
            }
        } else if !Rect::from_center_size(tf.translation, node.size).contains(pointer) {
            continue;
        }
        if let Some(subject) = ctx.resolve(help, el, text.map_or("", |t| t.last_text.as_str())) {
            let pos = if focus.is_some() { tf.translation } else { pointer };
            if best.as_ref().is_none_or(|(z, _)| order.map_or(0, |v| v.0) > *z) {
                best = Some((
                    order.map_or(0, |v| v.0),
                    Inspect(
                        subject,
                        pos * Vec2::new(
                            REF_W / win.physical_width() as f32,
                            REF_H / win.physical_height() as f32,
                        ),
                    ),
                ));
            }
        }
    }
    if let Some((_, message)) = best {
        out.write(message);
    }
}

#[test]
#[ignore = "installed help tables"]
fn inspection_original_help_and_costs() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let help = Help::load(&assets);
    for stat in STATS {
        assert!(help.stat(stat).is_some(), "{stat}");
    }
    assert!(help.skill("Disarm").is_some());
    assert!(matches!(help.skill("Sword"),Some(Subject::Help(_,lines)) if lines.len()==4));
    assert!(matches!(spell(&assets,13),Some(Subject::Help(_,lines)) if lines[2].contains("2 SP")));
}

#[test]
#[ignore = "installed MM6 inventory and help tables"]
fn inspect_portrait_and_stock_show_live_values_without_mutating() {
    use openmm_data::save::inventory::Stock;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::from_file(crate::mm6::game::save::slots::new_game_template()).unwrap();
    let mut party = Party::default();
    party.members[1].conditions = 2;
    save.party.characters[1].grant_personal(Personal::Bless, 5, 3, 200);
    save.party.grant_buff(PartyBuff::Torch, 1, 160, 1);
    let Some(Subject::Member { lines, .. }) = portrait(&assets, &save, &party, 1, 100) else {
        panic!()
    };
    assert!(lines.iter().any(|s| s.ends_with(assets.data().text.condition(2))));
    assert!(lines.contains(&"Bless   1h 40m".into()));
    assert!(lines.contains(&"Torch Light   1h 0m".into()));
    // The installed new.lod is rewritten by play and may hold empty racks.
    assert_eq!(
        save.party.refill_shop(assets.assets(), 1, u64::MAX / 2, &mut 0, |_| 0),
        Some(true)
    );
    let record = save.party.inspect_stock(1, Stock::Standard, 0).unwrap();
    assert!(
        Subject::Shop(record, "Shop price   23 gold".into())
            .card(&assets)
            .is_some()
    );
    assert_eq!(save.party.inspect_stock(1, Stock::Standard, 0), Some(record));
}
