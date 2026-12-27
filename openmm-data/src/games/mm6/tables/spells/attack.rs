//! Target shape and damage rolls from MM6 0x47f0a0 and the hit handler at 0x431867.
use super::SpellInfo;
use crate::assets::monsters::{combat::Combat, resist::Damage};

#[test]
fn native_damage_rolls() {
    let damage = |id, roll| Attack::new(id, 4, 0).unwrap().roll(100, &mut || roll);
    assert_eq!(damage(6, 5), 24);
    assert_eq!(damage(32, 1), 20);
    assert_eq!(damage(90, 9), 65);
    assert_eq!(damage(97, 24), 100);
    assert_eq!(Attack::new(32, 2, 1).unwrap().shots(), 1);
    for id in [9, 22, 43] {
        for (rank, count) in [8, 12, 16].into_iter().enumerate() {
            let attack = Attack::new(id, 2, rank).unwrap();
            assert_eq!(attack.shots(), if id == 43 { 1 } else { count });
            assert!(!attack.allowed(true, 12));
            assert!(attack.allowed(false, 12));
        }
    }
    assert!(Attack::new(84, 2, 1).unwrap().all_visible());
    assert_eq!(damage(24, 2), 6);
    assert_eq!(damage(30, 0), 9);
    assert_eq!(damage(30, 8), 41);
    assert_eq!(damage(44, 0), 33);
    assert_eq!(damage(95, 16), 0);
    assert_eq!(damage(95, 15), 100);
    assert_eq!(Attack::new(6, 2, 1).unwrap().radius(), Some(512));
    assert_eq!(Attack::new(7, 2, 1).unwrap().radius(), Some(1024));
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Attack {
    id: usize,
    level: i16,
    rank: usize,
}

impl Attack {
    pub(super) fn new(id: usize, level: i16, rank: usize) -> Option<Self> {
        matches!(
            id,
            2 | 4
                | 6
                | 7
                | 11
                | 13
                | 18
                | 20
                | 24
                | 28
                | 30
                | 35
                | 37
                | 39
                | 44
                | 45
                | 58
                | 65
                | 70
                | 76
                | 87
                | 95
                | 8
                | 9
                | 10
                | 15
                | 22
                | 26
                | 32
                | 41
                | 43
                | 82
                | 84
                | 90
                | 92
                | 96
                | 97
        )
        .then_some(Self { id, level, rank })
    }
    /// Fireball impact at 0x45d584 and Ring of Fire at 0x423999.
    pub fn radius(self) -> Option<u16> {
        match self.id {
            6 | 9 | 22 | 41 | 97 => Some(512),
            43 => Some([512, 1024, 1536][self.rank]),
            7 => Some(if self.rank == 0 { 512 } else { 1024 }),
            _ => None,
        }
    }
    pub fn centered_on_party(self) -> bool {
        self.id == 7 || self.all_visible()
    }
    pub fn all_visible(self) -> bool {
        matches!(self.id, 10 | 84 | 96)
    }
    pub fn undead_only(self) -> bool {
        self.id == 82
    }
    pub fn shots(self) -> usize {
        match self.id {
            8 | 15 | 92 => 3 + 2 * self.rank,
            9 | 22 => 8 + 4 * self.rank,
            26 => 1 + 2 * self.rank,
            _ => 1,
        }
    }
    pub fn allowed(self, indoor: bool, hour: u32) -> bool {
        match self.id {
            9 | 22 | 43 => !indoor,
            10 | 84 => indoor,
            // 0x42333a and 0x4297b7 test the same hour interval in opposite directions.
            87 | 96 => !indoor && ((5..21).contains(&hour) == (self.id == 87)),
            _ => true,
        }
    }
    pub fn moon_ray_amount(self, mut roll: impl FnMut() -> u64) -> Option<i16> {
        (self.id == 96).then(|| self.roll(0, &mut roll))
    }
    pub(super) fn roll(self, hp: i16, random: &mut impl FnMut() -> u64) -> i16 {
        let level = self.level;
        let mut dice = |n: i16, d: u64| (0..n).map(|_| 1 + (random() % d) as i16).sum::<i16>();
        match self.id {
            8 => 4 + dice(level, 3),
            9 => 8 + level,
            10 => 12 + level,
            15 => 2 + level,
            22 | 43 => 20 + level,
            26 => 2 + dice(level, 2),
            32 => 12 + dice(level, 2),
            41 => dice(level, 8),
            82 => 16 + dice(level, 16),
            84 => 25 + level,
            90 => 25 + dice(level, 10),
            92 => 6 + dice(level, 6),
            96 => dice(level, 4),
            97 => dice(level, 25),
            2 => dice(1, 8),
            4 => dice(level, 4),
            6 => dice(level, 6),
            7 => 6 + level,
            11 => 15 + dice(level, 15),
            13 => 1 + dice(1, 5),
            18 => dice(level, 8),
            20 => 10 + dice(level, 10),
            24 => dice(2, 3),
            28 => dice(level, 7),
            // 0x47f2a5 adds the zero-based remainder, unlike the text.
            30 => 9 + dice(level, 9) - level,
            35 => 2 + dice(1, 6),
            37 => 5 + dice(level, 3),
            39 => dice(level, 5),
            44 => ((i32::from(hp) * i32::from(25 + 2 * level)) / 100).min(i32::from(i16::MAX)) as i16,
            45 => dice(1, 6),
            58 => 5 + dice(level, 2),
            65 => 12 + dice(level, 12),
            70 => 8 + dice(level, 2),
            76 => 30 + dice(level, 5),
            87 => 20 + dice(level, 20),
            95 => {
                if dice(1, 100) <= (self.rank as i16 + 4) * level {
                    hp
                } else {
                    0
                }
            }
            _ => 0,
        }
    }

    pub fn damage(
        self,
        spell: &SpellInfo,
        defense: Combat,
        hp: i16,
        attack: i32,
        conditions: u32,
        mut roll: impl FnMut() -> u64,
    ) -> i16 {
        if matches!(self.id, 2 | 35 | 39 | 45) && !defense.hit(attack, 1, 5 * i32::from(self.level), roll()) {
            return 0;
        }
        let amount = crate::save::rest::fatigue::outgoing_damage(conditions, self.roll(hp, &mut roll));
        // Destroy Undead skips 421dc0 after the family check at 4318f3.
        if self.undead_only() {
            return amount;
        }
        let kind = match spell.resistance.to_ascii_lowercase().as_str() {
            "fire" => Damage::Fire,
            "elec" => Damage::Electricity,
            "cold" => Damage::Cold,
            "pois" => Damage::Poison,
            "phys" => Damage::Physical,
            _ => Damage::Magic,
        };
        defense.resist(kind, amount, roll)
    }

    pub fn splash(self, mut roll: impl FnMut() -> u64) -> i16 {
        if self.radius().is_some() && !self.centered_on_party() {
            self.roll(0, &mut roll)
        } else {
            0
        }
    }
}

#[test]
fn outdoor_rays_switch_at_dawn_and_nightfall() {
    let sun = Attack::new(87, 5, 0).unwrap();
    let moon = Attack::new(96, 5, 0).unwrap();
    for hour in 0..24 {
        let day = (5..=20).contains(&hour);
        assert_eq!(sun.allowed(false, hour), day);
        assert_eq!(moon.allowed(false, hour), !day);
        assert!(!sun.allowed(true, hour));
        assert!(!moon.allowed(true, hour));
    }
}

#[test]
fn direct_spell_damage_bounds_at_each_mastery() {
    // Skill four, before monster resistance. Include the fixed-dice beginner attacks.
    for (id, sides, low, high) in [
        (11, 15, 19, 75),
        (13, 5, 2, 6),
        (18, 8, 4, 32),
        (20, 10, 14, 50),
        (28, 7, 4, 28),
        (35, 6, 3, 8),
        (37, 3, 9, 17),
        (41, 8, 4, 32),
        (45, 6, 1, 6),
        (58, 2, 9, 13),
        (65, 12, 16, 60),
        (70, 2, 12, 16),
        (87, 20, 24, 100),
    ] {
        for rank in 0..3 {
            let attack = Attack::new(id, 4, rank).unwrap();
            let bounds = (attack.roll(100, &mut || 0), attack.roll(100, &mut || sides - 1));
            assert_eq!(bounds, (low, high), "spell {id}, rank {rank}");
        }
    }
}
