//! Monster spell names use the first word, including "Dispell Magic" and
//! "Psychic Shockt" in the installed table. See 0x448026–0x4482fc.
#[derive(Clone, Copy, Debug)]
pub struct MonsterSpell {
    chance: u8,
    pub id: u16,
    pub rank: usize,
    pub level: i16,
}
impl MonsterSpell {
    pub(super) fn from_saved(props: &crate::assets::ddm::CommonMonsterProps) -> Option<Self> {
        if props.spell_chance == 0
            || !matches!(
                props.spell,
                2 | 4 | 6 | 9 | 11 | 18 | 24 | 26 | 28 | 37 | 58 | 65 | 70 | 76 | 80 | 86 | 90 | 91 | 95
            )
        {
            return None;
        }
        Some(Self {
            chance: props.spell_chance,
            id: props.spell.into(),
            rank: usize::from((props.spell_skill >> 6).min(2)),
            level: (props.spell_skill & 63).into(),
        })
    }

    pub(super) fn parse(text: &str, chance: u8) -> Option<Self> {
        let mut fields = text.split(',');
        let id = match fields.next()?.split_whitespace().next()?.to_ascii_lowercase().as_str() {
            "fireball" => 6,
            "dispell" | "dispel" => 80,
            "harm" => 70,
            "flying" => 76,
            "meteor" => 9,
            "incinerate" => 11,
            "fire" => 4,
            "ice" => 28,
            "lightning" => 18,
            "mass" => 91,
            "psychic" => 65,
            "paralyze" => 86,
            "finger" => 95,
            "poison" => 26,
            "toxic" => 90,
            "deadly" => 37,
            "flame" => 2,
            "cold" => 24,
            "mind" => 58,
            _ => return None,
        };
        let rank = match fields.next()?.trim() {
            "N" => 0,
            "E" => 1,
            "M" => 2,
            _ => return None,
        };
        let level = fields.next()?.trim().parse::<u8>().ok()?.into();
        Some(Self {
            chance,
            id,
            rank,
            level,
        })
    }
    pub fn selected(self, roll: u64) -> bool {
        roll % 100 < u64::from(self.chance)
    }
}

#[test]
#[ignore = "uses the installed spell, missile and monster tables"]
fn native_monster_casts() {
    let Some(assets) = crate::assets::test_lod() else {
        return;
    };
    let data = assets.data();
    let mut count = 0;
    for stats in data.monsters.entries.values().filter(|s| s.spell != "0") {
        let spell = stats.combat().spell.unwrap_or_else(|| panic!("{:?}", stats.spell));
        assert!(data.spells_table.as_ref().unwrap().get(spell.id).is_some());
        assert_eq!(spell.selected(0), stats.atk2_chance > 0);
        assert!(!spell.selected(stats.atk2_chance.into()));
        if !matches!(spell.id, 80 | 91) {
            assert!(data.projectiles.spell(spell.id).is_some(), "{}", stats.spell);
        }
        count += 1;
    }
    assert_eq!(count, 55);
}

pub enum Delivery {
    Dispel,
    Curse,
    Meteor,
    Bolt,
}
impl MonsterSpell {
    // 0x4051cc dispatches by spell ID minus two.
    pub fn delivery(self) -> Delivery {
        match self.id {
            80 => Delivery::Dispel,
            91 => Delivery::Curse,
            9 => Delivery::Meteor,
            _ => Delivery::Bolt,
        }
    }
}
