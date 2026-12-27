//! Shared monster defense checks for melee, missiles and spells.
use super::{MonsterStats, combat::Combat};

#[test]
#[ignore = "uses installed monsters.txt"]
fn immunity_and_partial_resistance() {
    let Some(assets) = crate::assets::test_lod() else {
        return;
    };
    let db = &assets.data().monsters;
    let eye = db.get("Beholder", 1).unwrap().combat();
    assert_eq!(eye.resist(Damage::Cold, 75, || 0), 0);
    assert_eq!(eye.resist(Damage::Magic, 75, || 0), 0);
    assert_eq!(eye.resist(Damage::Fire, 75, || 29), 75);
    assert_eq!(eye.resist(Damage::Fire, 75, || 30), 4);
    assert_eq!(eye.resist(Damage::Poison, 75, || 30), 75);
}
#[test]
fn hit_thresholds_depend_on_range() {
    let guard = Combat::default();
    for (range, threshold) in [(0, 15), (1, 15), (2, 22), (3, 30)] {
        assert!(!guard.hit(1, range, 0, threshold - 1));
        assert!(guard.hit(1, range, 0, threshold));
        assert!(guard.hit(1, range, 5, threshold - 5));
    }
}
#[derive(Clone, Copy, Debug)]
pub enum Damage {
    Fire,
    Electricity,
    Cold,
    Poison,
    Physical,
    Magic,
    Energy,
}
impl MonsterStats {
    pub(super) fn resistances(&self) -> [u8; 6] {
        [
            self.resist_fire,
            self.resist_elec,
            self.resist_cold,
            self.resist_poison,
            self.resist_phys,
            self.resist_magic,
        ]
    }
}
impl Combat {
    /// 0x421cb0 raises the hit threshold for ranged attacks beyond the closest band.
    pub fn hit(self, attack: i32, range: u8, bonus: i32, roll: u64) -> bool {
        let armor = i64::from(self.armor) + 15;
        let size = (armor + 15 + 2 * i64::from(attack)).max(1) as u64;
        let threshold = match range {
            2 => armor + armor / 2,
            3 => armor * 2,
            _ => armor,
        };
        (roll % size) as i64 + i64::from(bonus) >= threshold
    }
    /// 0x421dc0 tries up to four successive halvings. Immune targets skip the rolls.
    pub fn resist(self, kind: Damage, mut amount: i16, mut random: impl FnMut() -> u64) -> i16 {
        // Energy has no entry in the six monster resistance columns.
        if matches!(kind, Damage::Energy) {
            return amount;
        }
        let rating = self.resistances[kind as usize];
        if rating >= 200 {
            return 0;
        }
        for _ in 0..4 {
            if random() % (30 + u64::from(rating)) < 30 {
                break;
            }
            amount /= 2;
        }
        amount
    }
}
