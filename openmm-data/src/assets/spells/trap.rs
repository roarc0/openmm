//! Map-triggered spells. MM6.exe 0x43ecbd uses a separate jump table from
//! player casts. The opcode's mastery is zero-based and there is no caster.
use super::{attack::Attack, boon::Boon, casting::CastingTable};

#[test]
#[ignore = "uses the installed spell and object tables"]
fn map_traps_have_their_own_spell_and_rank_mapping() {
    let Some(a) = crate::assets::test_lod() else { return };
    let data = a.data();
    let cast = |id, rank, level| data.casting.event_spell(id, rank, level);
    for spell in [2, 35, 45] {
        let Some((_, EventSpell::Bolt(b))) = cast(spell, 0, 2) else {
            panic!()
        };
        assert_eq!(b.id, 24);
        assert_eq!(b.damage(5, || 2), 6);
        assert_eq!(data.projectiles.spell(b.id), Some(3010));
    }
    for (rank, count) in [(0, 3), (1, 5), (2, 7)] {
        let Some((_, EventSpell::Bolt(b))) = cast(15, rank, 100) else {
            panic!()
        };
        assert_eq!(b.shots(), count);
        assert_eq!(b.damage(10, || 0), 102);
    }
    assert!(matches!(cast(91, 1, 3), Some((_, EventSpell::Curse))));
    assert!(matches!(cast(83, 2, 64), Some((_, EventSpell::Boon(_)))));
    assert!(cast(98, 0, 1).is_none());
    assert!(cast(6, 3, 1).is_none());
    assert!(cast(6, 1, -1).is_none());
}

#[derive(Clone, Copy)]
pub enum EventSpell {
    Bolt(Bolt),
    Curse,
    Boon(Boon),
}

#[derive(Clone, Copy)]
pub struct Bolt {
    pub id: u16,
    pub monster: Option<crate::assets::monsters::behavior::Preference>,
    attack: Option<Attack>,
}

impl CastingTable {
    pub fn event_spell(&self, id: i32, rank: i32, level: i32) -> Option<(u32, EventSpell)> {
        if !(0..=2).contains(&rank) || !(0..=255).contains(&level) {
            return None;
        }
        let rank = rank as usize;
        let level = level as i16;
        // The three low-tier arrows all fall through Cold Beam at 0x43ecc4.
        let id = match id {
            2 | 35 | 45 => 24,
            _ => usize::try_from(id).ok()?,
        };
        let effect = match id {
            46 | 56 | 59 | 83 => EventSpell::Boon(Boon::new(id, level, rank)?),
            91 => EventSpell::Curse,
            4 | 6 | 9 | 11 | 13 | 15 | 18 | 20 | 22 | 24 | 26 | 28 | 30 | 32 | 34 | 37 | 39 | 41 | 44 | 58 | 65
            | 70 | 76 | 82 | 87 | 90 | 92 | 97 => EventSpell::Bolt(Bolt {
                id: id as u16,
                monster: None,
                attack: Attack::new(id, level, rank),
            }),
            _ => return None,
        };
        Some((self.sound(id)?, effect))
    }
}
impl Bolt {
    pub fn from_monster(
        spell: crate::assets::monsters::casting::MonsterSpell,
        preference: crate::assets::monsters::behavior::Preference,
    ) -> Self {
        Self {
            id: spell.id,
            attack: Attack::new(spell.id.into(), spell.level, spell.rank),
            monster: Some(preference),
        }
    }
    pub fn paralyzes(self) -> bool {
        self.monster.is_some() && self.id == 86
    }

    pub fn shots(self) -> usize {
        match self.id {
            9 | 15 | 22 | 26 | 92 => self.attack.map_or(1, Attack::shots),
            _ => 1,
        }
    }
    pub fn radius(self) -> Option<u16> {
        self.attack.and_then(Attack::radius)
    }
    pub fn damage(self, hp: i16, mut random: impl FnMut() -> u64) -> i16 {
        self.attack.map_or(0, |a| a.roll(hp, &mut random))
    }
}
