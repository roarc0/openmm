//! MONSTERS.TXT treasure and per-actor overrides. MM6.exe 0x421686–0x4219A3.
use super::MonsterStats;

#[derive(Clone, Copy, Debug, Default)]
pub struct Treasure {
    count: u8,
    sides: u8,
    chance: u8,
    level: u8,
    kind: u8,
    fixed: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Search {
    pub gold: i32,
    pub item: Option<u16>,
    pub remains: bool,
}

impl Treasure {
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
        let kind = match item.get(1..).unwrap_or("") {
            "weapon" => 20,
            "armor" => 21,
            "sword" => 23,
            "dagger" => 24,
            "axe" => 25,
            "spear" => 26,
            "bow" => 27,
            "mace" => 28,
            "misc" => 29,
            "staff" => 30,
            "leather" => 31,
            "chain" => 32,
            "plate" => 33,
            "shield" => 34,
            "cape" | "cloak" => 37,
            "ring" => 40,
            "amulet" => 41,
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

    pub fn search(self, assets: &crate::Assets, mut roll: impl FnMut(usize) -> usize) -> Search {
        let mut result = Search::default();
        if self.sides != 0 {
            result.gold = (0..self.count).map(|_| 1 + roll(self.sides.into()) as i32).sum();
        }
        if self.fixed != 0 {
            result.item = Some(self.fixed);
        } else if roll(100) < self.chance.into() && self.level != 0 {
            result.item = crate::save::inventory::rewards::treasure(assets, self.level, self.kind, &mut roll);
            result.remains = result.item.is_some() && roll(100) >= 90;
        }
        result
    }
}

#[test]
#[ignore = "uses the installed monster and treasure tables"]
fn corpse_gold_fixed_items_and_repeat_boundary() {
    let Some(a) = crate::assets::test_lod() else { return };
    let db = &a.data().monsters;
    let goblin = db.get("Goblin", 1).unwrap().combat().treasure;
    assert_eq!(goblin.search(&a, |_| 0).gold, 4);
    assert_eq!(goblin.search(&a, |n| n - 1).gold, 16);
    let archer = db.get("Archer", 1).unwrap().combat().treasure;
    assert_eq!(archer.search(&a, |_| 5).item, None);
    for last in [89, 90] {
        let mut rolls = [0, 0, 0, 4, 0, last].into_iter();
        let r = archer.search(&a, |_| rolls.next().unwrap());
        assert_eq!(r.gold, 3);
        assert!(r.item.is_some());
        assert_eq!(r.remains, last == 90);
    }
    let fixed = Treasure { fixed: 543, ..archer };
    assert_eq!(
        fixed.search(&a, |_| 0),
        Search {
            gold: 3,
            item: Some(543),
            remains: false
        }
    );
}
