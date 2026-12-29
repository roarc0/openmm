//! Per-instance combat records in MM6 DDM and DLV data.
use super::super::{behavior::Preference, casting::MonsterSpell};
use super::{Attack, Combat, Dice, Hit, Missile};
use crate::assets::ddm::{CommonMonsterProps, MonsterAttackInfo};

impl Combat {
    /// VI reads armor at actor +0x60 (0x421CBE) and resistances at
    /// +0x50..=0x55 (0x421DC0). A placement-only row has no stat block.
    pub(crate) fn restore_defenses(&mut self, props: &CommonMonsterProps) {
        if props.level == 0 || props.full_hp <= 0 {
            return;
        }
        self.armor = props.armor_class;
        self.resistances = [
            props.fire_resistance,
            props.elec_resistance,
            props.cold_resistance,
            props.poison_resistance,
            props.phys_resistance,
            props.magic_resistance,
        ];
    }

    pub(crate) fn restore_attacks(&mut self, props: &CommonMonsterProps) {
        // Old exported rows may only contain placement and HP. Keep the
        // installed profile intact if there is no usable primary record.
        if props.level == 0 || props.attack1.damage_dice_count == 0 {
            return;
        }
        let preference = Preference(props.pref_class);
        let decode = |a: MonsterAttackInfo| {
            let dice = Dice {
                count: a.damage_dice_count,
                sides: std::num::NonZeroU8::new(a.damage_dice_sides)?,
                bonus: props.attack1.damage_add,
            };
            Attack::from_codes(props.level, self.monster_id, preference, a.attack_type, a.missile, dice)
        };
        let Some(primary) = decode(props.attack1) else { return };
        self.primary = Some(primary);
        self.secondary = (props.attack2_chance > 0).then(|| decode(props.attack2)).flatten();
        self.chance = props.attack2_chance;
        self.level = props.level;
        self.preference = preference;
        self.spell = MonsterSpell::from_saved(props);
    }
}

impl Attack {
    pub(super) fn from_codes(
        level: u8,
        monster: u16,
        preference: Preference,
        kind: u8,
        missile: u8,
        dice: Dice,
    ) -> Option<Self> {
        // Damage dispatch at 0x47fb48 and projectile selection at 0x404f60.
        let hit = Hit {
            level,
            dice,
            resistance: match kind {
                0 | 6 => None,
                1 => Some(4),
                2..=5 => Some(usize::from(kind - 2)),
                _ => return None,
            },
        };
        let id = match missile {
            0 => return Some(Self::Melee(hit)),
            7 if (148..=150).contains(&monster) => 590,
            1..=9 => 500 + 10 * i16::from(missile - 1),
            _ => return None,
        };
        Some(Self::Projectile(Missile {
            id,
            hit,
            preference,
            effects: Default::default(),
        }))
    }
}

#[test]
fn saved_goblin_reselects_its_own_attack_at_impact() {
    let mut combat = Combat::default();
    let props = CommonMonsterProps {
        level: 220,
        attack1: MonsterAttackInfo {
            damage_dice_count: 1,
            damage_dice_sides: 1,
            damage_add: 4,
            ..Default::default()
        },
        attack2: MonsterAttackInfo {
            damage_dice_count: 2,
            damage_dice_sides: 1,
            damage_add: 15,
            ..Default::default()
        },
        attack2_chance: 100,
        pref_class: 6,
        ..Default::default()
    };
    combat.restore_attacks(&props);
    assert_eq!(combat.preference.0, 6);
    assert_eq!(
        combat.melee_impact(true, || 0).unwrap().hit().dice.bounds(false),
        (6, 6)
    );
    combat.restore_attacks(&CommonMonsterProps {
        attack2_chance: 0,
        ..props
    });
    assert_eq!(
        combat.melee_impact(true, || 0).unwrap().hit().dice.bounds(false),
        (5, 5)
    );
    combat.restore_attacks(&CommonMonsterProps {
        spell: 2,
        spell_chance: 100,
        spell_skill: 10,
        ..props
    });
    assert_eq!(
        combat.melee_impact(true, || 0).unwrap().hit().dice.bounds(false),
        (5, 6)
    );
}

#[test]
fn placement_only_keeps_template_defenses_but_zero_is_a_valid_override() {
    let mut combat = Combat {
        armor: 12,
        resistances: [50; 6],
        ..Default::default()
    };
    let mut row = CommonMonsterProps::default();
    combat.restore_defenses(&row);
    assert_eq!(combat.armor(), 12);
    assert_eq!(combat.resistances, [50; 6]);
    row.level = 1;
    row.full_hp = 25;
    row.elec_resistance = 1;
    row.cold_resistance = 2;
    row.poison_resistance = 3;
    row.phys_resistance = 4;
    row.magic_resistance = 5;
    combat.restore_defenses(&row);
    assert_eq!(combat.armor(), 0);
    assert_eq!(combat.resistances, [0, 1, 2, 3, 4, 5]);
}
