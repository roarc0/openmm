//! MONSTERS.TXT treasure and per-actor overrides. MM6.exe 0x421686–0x4219A3.
use super::MonsterStats;
use crate::save::{inventory::rewards::LootItem, party::SaveParty};

#[derive(Clone, Copy, Debug, Default)]
pub struct Treasure {
    pub(super) count: u8,
    pub(super) sides: u8,
    pub(super) chance: u8,
    pub(super) level: u8,
    pub(super) kind: u8,
    fixed: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Search {
    pub gold: i32,
    pub item: Option<LootItem>,
    pub remains: bool,
}

/// Item branch of a successful search, before checking inventory space.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropRule {
    Fixed(u16),
    Random { level: u8, kind: u8, chance: u8 },
}

impl Treasure {
    /// VI 0x42926F–0x429282 clears gold dice and random items, leaving fixed rewards intact.
    pub fn without_random_loot(self) -> Self {
        Self {
            fixed: self.fixed,
            ..Self::default()
        }
    }

    pub fn drop_rule(self) -> Option<DropRule> {
        if self.fixed != 0 {
            Some(DropRule::Fixed(self.fixed))
        } else if self.chance > 0 && self.level > 0 {
            Some(DropRule::Random {
                level: self.level,
                kind: self.kind,
                chance: self.chance,
            })
        } else {
            None
        }
    }

    pub(super) fn parse(stats: &MonsterStats) -> Self {
        let text = stats.treasure.trim().to_ascii_lowercase();
        let (chance, body) = text
            .split_once('%')
            .map_or((100, text.as_str()), |(p, s)| (p.parse().unwrap_or(0), s));
        let (dice, item) = body.split_once('l').unwrap_or((body, ""));
        let (n, d) = dice.trim_end_matches('+').split_once('d').unwrap_or(("0", "0"));
        let level = item
            .as_bytes()
            .first()
            .and_then(|b| b.checked_sub(b'0'))
            .filter(|n| (1..=6).contains(n))
            .unwrap_or(0);
        let kind = match item.get(1..).unwrap_or("").trim() {
            "weapon" => 20,
            "armor" => 21,
            "misc" => 22,
            "sword" => 23,
            "dagger" => 24,
            "axe" => 25,
            "spear" => 26,
            "bow" => 27,
            "mace" => 28,
            "club" => 29,
            "staff" => 30,
            "leather" => 31,
            "chain" => 32,
            "plate" => 33,
            "shield" => 34,
            "helm" => 35,
            "belt" => 36,
            "cape" | "cloak" => 37,
            "gauntlets" => 38,
            "boots" => 39,
            "ring" => 40,
            "amulet" => 41,
            "wand" => 42,
            "scroll" => 43,
            _ => 0,
        };
        Self {
            count: n.parse::<u16>().unwrap_or(0) as u8,
            sides: d.parse().unwrap_or(0),
            chance,
            level,
            kind,
            fixed: stats.quest_item.into(),
        }
    }

    pub(crate) fn placed(self, actor: &crate::assets::ddm::DdmActor) -> Self {
        let p = &actor.common_props;
        let fixed = u16::try_from(p.quest_item)
            .ok()
            .filter(|n| *n > 0)
            .or((actor.carried_item != 0).then_some(actor.carried_item))
            .unwrap_or(self.fixed);
        if p.monlist_id == 0 && p.full_hp == 0 {
            return Self { fixed, ..self };
        }
        Self {
            count: p.treasure_dice_count,
            sides: p.treasure_dice_sides,
            chance: p.treasure_item_percent,
            level: p.treasure_item_level,
            kind: p.treasure_item_type,
            fixed,
        }
    }

    pub fn search(self, assets: &crate::Assets, party: &mut SaveParty, mut roll: impl FnMut(usize) -> usize) -> Search {
        let mut result = Search::default();
        if self.sides != 0 {
            result.gold = (0..self.count).map(|_| 1 + roll(self.sides.into()) as i32).sum();
        }
        if self.fixed != 0 {
            result.item = Some(LootItem::Fixed(self.fixed));
        } else if roll(100) < self.chance.into() && self.level != 0 {
            result.item = party
                .roll_treasure(assets, self.level, self.kind, &mut roll)
                .map(LootItem::Generated);
            result.remains = result.item.is_some() && roll(100) >= 90;
        }
        result
    }
}

#[test]
#[ignore = "uses the installed monster and treasure tables"]
fn corpse_gold_fixed_items_and_repeat_boundary() {
    let a = crate::test_lod().expect("installed MM6 archives");
    let mut party = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
    let db = &a.data().monsters;
    let goblin = db.get("Goblin", 1).unwrap().combat().treasure;
    assert_eq!(goblin.search(&a, &mut party, |_| 0).gold, 4);
    assert_eq!(goblin.search(&a, &mut party, |n| n - 1).gold, 16);
    let archer = db.get("Archer", 1).unwrap().combat().treasure;
    assert_eq!(archer.search(&a, &mut party, |_| 5).item, None);
    for last in [89, 90] {
        let mut rolls = [0, 0, 0, 4, 0, last].into_iter();
        let r = archer.search(&a, &mut party, |_| rolls.next().unwrap());
        assert_eq!(r.gold, 3);
        assert!(r.item.is_some());
        assert_eq!(r.remains, last == 90);
    }
    let fixed = Treasure { fixed: 543, ..archer };
    assert_eq!(
        archer.without_random_loot().search(&a, &mut party, |_| 0),
        Search::default()
    );
    let raised = fixed
        .without_random_loot()
        .search(&a, &mut party, |_| panic!("fixed reward needs no roll"));
    assert_eq!(raised.gold, 0);
    assert_eq!(raised.item, Some(LootItem::Fixed(543)));
    assert_eq!(
        fixed.search(&a, &mut party, |_| 0),
        Search {
            gold: 3,
            item: Some(LootItem::Fixed(543)),
            remains: false
        }
    );
}

#[test]
#[ignore = "uses installed equipment, treasure and bonus tables"]
fn corpse_rolls_one_complete_item_and_charges_random_wands() {
    use crate::save::inventory::equipment::Location;
    let a = crate::test_lod().expect("installed MM6 archives");
    let mut party = SaveParty::parse(&[0; crate::save::party::PARTY_BIN_SIZE]);
    let mut stats = a.data().monsters.get("Goblin", 1).unwrap().clone();
    stats.quest_item = 0;
    for (kind, suffix) in [(23, "Sword"), (40, "Ring"), (42, "Wand"), (0, "")] {
        stats.treasure = format!("100%L6{suffix}");
        let drop = Treasure::parse(&stats);
        assert_eq!(drop.kind, kind);
        let result = drop.search(&a, &mut party, |n| if n == 6 { 5 } else { 0 });
        let item = result.item.unwrap();
        let c = &mut party.characters[0];
        assert!(c.receive_loot(&a, item));
        let saved = SaveParty::parse(&party.to_bytes());
        let found = saved.characters[0].inspect_item(Location::Pack(0)).unwrap();
        assert_eq!(found.id, item.id());
        let info = a.data().items_table.as_ref().unwrap().get(found.id).unwrap();
        match kind {
            23 => assert!(found.enchantment(&a).is_some()),
            40 => assert!(found.enchantment(&a).unwrap().starts_with('+')),
            42 => assert_eq!(found.charges(), info.mod2 as u32 + 5),
            _ => {
                assert_eq!(found.id, 400);
                assert!(!found.identified());
                let mut reloaded = saved;
                let duplicate = drop.search(&a, &mut reloaded, |_| 0).item.unwrap();
                assert!(duplicate.id() < 400);
            }
        }
        assert!(party.characters[0].surrender(found.id));
    }
}
