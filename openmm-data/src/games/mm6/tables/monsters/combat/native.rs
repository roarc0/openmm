//! Per-instance combat records in MM6 DDM and DLV data.
use super::super::{behavior::Preference, casting::MonsterSpell};
use super::{Attack, Combat, Dice, Hit, Missile, MonsterStats};
use crate::assets::ddm::{CommonMonsterProps, MonsterAttackInfo};

impl MonsterStats {
    /// Fresh encounters take their definition from the installed tables.
    /// The recovery field in a map actor is a countdown, initially zero.
    pub(crate) fn native_props(&self, index: u8) -> CommonMonsterProps {
        use super::super::{behavior::Temperament, bonus::Bonus, loot::Treasure};
        use crate::assets::actor_enums::{MonsterAIType as Ai, MonsterMovementType as Move};
        use crate::save::inventory::equipment::gear_attack::GearAttack;
        let treasure = Treasure::parse(self);
        let movement = match self.move_type.as_bytes().first().map(u8::to_ascii_lowercase) {
            Some(b's') => Move::Short,
            Some(b'm') => Move::Medium,
            Some(b'l') => Move::Long,
            Some(b'g') => Move::Global,
            _ => Move::Free,
        };
        let ai = match Temperament::from_table(&self.ai_type) {
            Temperament::Suicidal => Ai::Suicide,
            Temperament::Wimp => Ai::Wimp,
            Temperament::Normal => Ai::Normal,
            Temperament::Aggress => Ai::Aggressive,
        };
        let (bonus, bonus_mul) = Bonus::native(&self.bonus_type)
            .or_else(|| GearAttack::native(&self.bonus_type))
            .unwrap_or((0, 1));
        let attack = |kind: &str, missile: &str, damage: &str| {
            let (attack_type, missile) = Attack::codes(kind, missile).unwrap_or_default();
            let dice = Dice::parse(damage);
            MonsterAttackInfo {
                attack_type,
                missile,
                damage_dice_count: dice.map_or(0, |d| d.count),
                damage_dice_sides: dice.map_or(1, |d| d.sides.get()),
                damage_add: dice.map_or(0, |d| d.bonus),
            }
        };
        let mut attack2 = attack(&self.atk2_type, &self.atk2_missile, &self.atk2_damage);
        // Only the primary missile accepts the abbreviated token.
        if self.atk2_missile.eq_ignore_ascii_case("pois") {
            attack2.missile = 0;
        }
        let spell = MonsterSpell::parse(&self.spell, self.atk2_chance);
        CommonMonsterProps {
            monlist_id: index,
            level: self.level,
            treasure_item_percent: if matches!(self.treasure.trim(), "" | "0") {
                0
            } else {
                treasure.chance
            },
            treasure_dice_count: treasure.count,
            treasure_dice_sides: treasure.sides,
            treasure_item_level: treasure.level,
            treasure_item_type: treasure.kind,
            fly: u8::from(self.can_fly),
            move_type: movement as u8,
            ai_type: ai as u8,
            hostile_type: self.hostile_type,
            pref_class: Preference::parse(&self.preferred_target).0,
            pref_num: self
                .preferred_target
                .bytes()
                .find(u8::is_ascii_digit)
                .map_or(0, |n| n - b'0'),
            bonus,
            bonus_mul,
            attack1: attack(&self.atk1_type, &self.atk1_missile, &self.atk1_damage),
            attack2_chance: self.atk1_chance,
            attack2,
            spell_chance: self.atk2_chance,
            spell: spell.map_or(0, |s| s.id as u8),
            spell_skill: spell.map_or(0, |s| (s.rank as u8) << 6 | s.level as u8),
            fire_resistance: self.resist_fire,
            elec_resistance: self.resist_elec,
            cold_resistance: self.resist_cold,
            poison_resistance: self.resist_poison,
            phys_resistance: self.resist_phys,
            magic_resistance: self.resist_magic,
            quest_item: self.quest_item.into(),
            full_hp: self.hp.into(),
            armor_class: self.armor_class.into(),
            experience: self.experience,
            move_speed: self.speed.into(),
            ..Default::default()
        }
    }
}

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

#[test]
fn fresh_native_stats_encode_attacks_without_starting_recovery() {
    use crate::assets::monsters::MonsterStatsTable;
    let row = concat!(
        "\n\n\n12\tTestA\tGuard\t8\t40\t10\t200\t35%2D8+L2Bow\t0\t",
        "Y\tLong\tWimp\t4\t222\t77\tK2\tPoison2x3\t",
        "Phys\t2D6+2\t0\t25\tPois\t1D4+3\tPois\t15\t",
        "Fireball,E,5\t10\t0\t0\t0\t0\t0\t0"
    );
    let table = MonsterStatsTable::parse(row).unwrap();
    let mut stats = table.by_monlist_id(11).unwrap().clone();
    let p = stats.native_props(11);
    assert_eq!(
        (p.fly, p.move_type, p.ai_type, p.pref_class, p.pref_num),
        (1, 2, 1, 1, 2)
    );
    assert_eq!(
        (p.treasure_item_percent, p.treasure_item_type, p.treasure_item_level),
        (35, 27, 2)
    );
    assert_eq!((p.bonus, p.bonus_mul), (7, 3));
    assert_eq!(
        (
            p.attack1.damage_dice_count,
            p.attack1.damage_dice_sides,
            p.attack1.damage_add
        ),
        (2, 6, 2)
    );
    assert_eq!(
        (
            p.attack2_chance,
            p.attack2.attack_type,
            p.attack2.missile,
            p.attack2.damage_add
        ),
        (25, 5, 0, 3)
    );
    assert_eq!((p.spell_chance, p.spell, p.spell_skill), (15, 6, 0x45));
    assert_eq!((p.move_speed, p.attack_recovery), (222, 0));
    stats.bonus_type = "Pois2".into();
    stats.atk2_damage = "0".into();
    stats.treasure = "0".into();
    let p = stats.native_props(11);
    assert_eq!(
        (p.bonus, p.attack2.damage_dice_sides, p.treasure_item_percent),
        (0, 1, 0)
    );
    stats.bonus_type = "BrkArmorx4".into();
    let p = stats.native_props(11);
    assert_eq!((p.bonus, p.bonus_mul), (18, 4));
}
