// MM6 SaveCharacter parser.
//
// Each character occupies 0x161C (5660) bytes inside `party.bin`.
// Four characters start at offset 0x02C4 in party.bin.
//
// Stores a full copy of the raw bytes for round-trip fidelity --
// fields we don't parse stay intact through parse -> to_bytes cycles.

/// Size of a single character record in bytes.
pub const CHARACTER_SIZE: usize = 0x161C; // 5660

// ── Binary layout offsets ──────────────────────────────────────────
const FACE_OFFSET: usize = 0x0000;
const NAME_OFFSET: usize = 0x0001;
const NAME_LEN: usize = 16; // null-terminated, max 15 chars + null
const SEX_OFFSET: usize = 0x0011;
const CLASS_OFFSET: usize = 0x0012;
const STATS_OFFSET: usize = 0x0014; // 7 × (base i16, bonus i16) = 28 bytes
const STAT_COUNT: usize = 7;
const STAT_PAIR_SIZE: usize = 4; // base i16 + bonus i16
const LEVEL_OFFSET: usize = 0x0032;
const SKILLS_OFFSET: usize = 0x0060;
const SKILLS_LEN: usize = 31;
const RESISTANCES_OFFSET: usize = 0x1254; // 5 × (base i16, bonus i16) = 20 bytes
const RESISTANCE_COUNT: usize = 5;
const RECOVERY_DELAY_OFFSET: usize = 0x137C;
const SKILL_POINTS_OFFSET: usize = 0x1410;
const HP_OFFSET: usize = 0x1414;
const SP_OFFSET: usize = 0x1418;
const BIRTH_YEAR_OFFSET: usize = 0x141C;
const EXPERIENCE_OFFSET: usize = 0x1420;

/// Parsed MM6 character from a save file.
#[derive(Debug, Clone)]
pub struct SaveCharacter {
    /// Raw bytes for round-trip serialization.
    pub(super) raw: Vec<u8>,

    pub face: u8,
    pub name: String,
    /// 0 = male, 1 = female.
    pub sex: u8,
    /// Class index, grouped by family with three promotion tiers.
    pub class: u8,
    /// Base character level.
    pub level: i16,
    /// Base stats: Might, Intellect, Personality, Endurance, Speed, Accuracy, Luck.
    pub base_stats: [i16; STAT_COUNT],
    /// Bonus stats (same order as base_stats).
    pub stat_bonuses: [i16; STAT_COUNT],
    /// Skill levels (31 skills).
    pub skills: [u8; SKILLS_LEN],
    /// Base resistances: Fire, Elec, Cold, Poison, Magic.
    pub resistances: [i16; RESISTANCE_COUNT],
    /// Bonus resistances (same order).
    pub resistance_bonuses: [i16; RESISTANCE_COUNT],
    /// Recovery delay in ticks.
    pub recovery_delay: i16,
    /// Current hit points.
    pub hp: i32,
    /// Current spell points.
    pub sp: i32,
    /// Character birth year.
    pub birth_year: i32,
    /// Total experience points.
    pub experience: i64,
    /// Unspent skill points.
    pub skill_points: i32,
}

/// Read stat or resistance pairs (base i16, bonus i16) from contiguous memory.
fn read_i16_pairs<const N: usize>(data: &[u8], offset: usize) -> ([i16; N], [i16; N]) {
    let mut base = [0i16; N];
    let mut bonus = [0i16; N];
    for i in 0..N {
        let off = offset + i * STAT_PAIR_SIZE;
        base[i] = i16::from_le_bytes([data[off], data[off + 1]]);
        bonus[i] = i16::from_le_bytes([data[off + 2], data[off + 3]]);
    }
    (base, bonus)
}

/// Write stat or resistance pairs back into a buffer.
fn write_i16_pairs<const N: usize>(buf: &mut [u8], offset: usize, base: &[i16; N], bonus: &[i16; N]) {
    for i in 0..N {
        let off = offset + i * STAT_PAIR_SIZE;
        buf[off..off + 2].copy_from_slice(&base[i].to_le_bytes());
        buf[off + 2..off + 4].copy_from_slice(&bonus[i].to_le_bytes());
    }
}

// Character records store Cold before Electricity. Keep the public arrays
// in EVT order for the character sheet and combat (0x440246, 0x441b1b).
fn resistance_order(mut values: [i16; RESISTANCE_COUNT]) -> [i16; RESISTANCE_COUNT] {
    values.swap(1, 2);
    values
}

impl SaveCharacter {
    /// Parse a character from raw bytes. Panics if `data.len() < CHARACTER_SIZE`.
    pub fn parse(data: &[u8]) -> Self {
        assert!(
            data.len() >= CHARACTER_SIZE,
            "SaveCharacter::parse: need {} bytes, got {}",
            CHARACTER_SIZE,
            data.len()
        );

        let raw = data[..CHARACTER_SIZE].to_vec();

        let face = data[FACE_OFFSET];

        // Name: 16 bytes, null-terminated.
        let name_bytes = &data[NAME_OFFSET..NAME_OFFSET + NAME_LEN];
        let name = super::header::read_fixed_str(name_bytes);

        let sex = data[SEX_OFFSET];
        let class = data[CLASS_OFFSET];
        let level = i16::from_le_bytes([data[LEVEL_OFFSET], data[LEVEL_OFFSET + 1]]);

        let (base_stats, stat_bonuses) = read_i16_pairs::<STAT_COUNT>(data, STATS_OFFSET);

        let mut skills = [0u8; SKILLS_LEN];
        skills.copy_from_slice(&data[SKILLS_OFFSET..SKILLS_OFFSET + SKILLS_LEN]);

        let (resistances, resistance_bonuses) = read_i16_pairs::<RESISTANCE_COUNT>(data, RESISTANCES_OFFSET);

        let recovery_delay = i16::from_le_bytes([data[RECOVERY_DELAY_OFFSET], data[RECOVERY_DELAY_OFFSET + 1]]);

        let hp = i32::from_le_bytes(data[HP_OFFSET..HP_OFFSET + 4].try_into().unwrap());
        let sp = i32::from_le_bytes(data[SP_OFFSET..SP_OFFSET + 4].try_into().unwrap());
        let birth_year = i32::from_le_bytes(data[BIRTH_YEAR_OFFSET..BIRTH_YEAR_OFFSET + 4].try_into().unwrap());
        let experience = i64::from_le_bytes(data[EXPERIENCE_OFFSET..EXPERIENCE_OFFSET + 8].try_into().unwrap());
        let skill_points = i32::from_le_bytes(data[SKILL_POINTS_OFFSET..SKILL_POINTS_OFFSET + 4].try_into().unwrap());

        Self {
            raw,
            face,
            name,
            sex,
            class,
            level,
            base_stats,
            stat_bonuses,
            skills,
            resistances: resistance_order(resistances),
            resistance_bonuses: resistance_order(resistance_bonuses),
            recovery_delay,
            hp,
            sp,
            birth_year,
            experience,
            skill_points,
        }
    }

    /// Serialize back to bytes, patching parsed fields into the raw copy.
    /// Fields we don't parse stay exactly as they were in the original data.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut buf = self.raw.clone();

        buf[FACE_OFFSET] = self.face;

        super::header::write_fixed_str(&mut buf[NAME_OFFSET..NAME_OFFSET + NAME_LEN], &self.name);

        buf[SEX_OFFSET] = self.sex;
        buf[CLASS_OFFSET] = self.class;
        buf[LEVEL_OFFSET..LEVEL_OFFSET + 2].copy_from_slice(&self.level.to_le_bytes());

        write_i16_pairs(&mut buf, STATS_OFFSET, &self.base_stats, &self.stat_bonuses);

        buf[SKILLS_OFFSET..SKILLS_OFFSET + SKILLS_LEN].copy_from_slice(&self.skills);

        write_i16_pairs(
            &mut buf,
            RESISTANCES_OFFSET,
            &resistance_order(self.resistances),
            &resistance_order(self.resistance_bonuses),
        );

        buf[RECOVERY_DELAY_OFFSET..RECOVERY_DELAY_OFFSET + 2].copy_from_slice(&self.recovery_delay.to_le_bytes());
        buf[SKILL_POINTS_OFFSET..SKILL_POINTS_OFFSET + 4].copy_from_slice(&self.skill_points.to_le_bytes());
        buf[HP_OFFSET..HP_OFFSET + 4].copy_from_slice(&self.hp.to_le_bytes());
        buf[SP_OFFSET..SP_OFFSET + 4].copy_from_slice(&self.sp.to_le_bytes());
        buf[BIRTH_YEAR_OFFSET..BIRTH_YEAR_OFFSET + 4].copy_from_slice(&self.birth_year.to_le_bytes());
        buf[EXPERIENCE_OFFSET..EXPERIENCE_OFFSET + 8].copy_from_slice(&self.experience.to_le_bytes());

        buf
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Offset where characters start in party.bin.
    const PARTY_CHARS_OFFSET: usize = 0x02C4;

    /// Extract character N (0-based) from party.bin bytes.
    fn char_slice(party: &[u8], index: usize) -> &[u8] {
        let start = PARTY_CHARS_OFFSET + index * CHARACTER_SIZE;
        &party[start..start + CHARACTER_SIZE]
    }

    #[test]
    fn parse_starting_characters() {
        let Some(save) = crate::save::test_save() else { return };
        let party = save.get_file("party.bin").unwrap();
        if !crate::save::is_newsorpi(&save) && !crate::save::unnamed_template(&save) {
            for i in 0..4 {
                let raw = char_slice(&party, i);
                let member = SaveCharacter::parse(raw);
                assert!(member.name == crate::save::header::read_fixed_str(&raw[1..17]));
                assert_eq!((member.sex, member.class), (raw[17], raw[18]));
                assert_eq!(member.hp, i32::from_le_bytes(raw[0x1414..0x1418].try_into().unwrap()));
            }
            return;
        }
        let (members, first_hp) = if crate::save::is_newsorpi(&save) {
            (
                [("Alec", 0, 2), ("Joann", 0, 14), ("Drako", 0, 17), ("Jay", 0, 8)],
                1030,
            )
        } else {
            (
                [
                    ("Roderick", 0, 9),
                    ("Alexis", 1, 12),
                    ("Serena", 1, 3),
                    ("Zoltan", 0, 6),
                ],
                31,
            )
        };
        for (index, expected) in members.into_iter().enumerate() {
            let member = SaveCharacter::parse(char_slice(&party, index));
            assert_eq!((member.name.as_str(), member.sex, member.class), expected);
            if index == 0 {
                assert_eq!(member.hp, first_hp);
            }
        }
    }

    #[test]
    fn round_trip_all_characters() {
        let Some(save) = crate::save::test_save() else { return };
        let party = save.get_file("party.bin").unwrap();
        for i in 0..4 {
            let original = char_slice(&party, i);
            let parsed = SaveCharacter::parse(original);
            let serialized = parsed.to_bytes();
            assert_eq!(
                serialized.as_slice(),
                original,
                "round-trip mismatch for character {}",
                i
            );
        }
    }
}

#[test]
fn level_is_independent_of_personality() {
    let mut raw = [0; CHARACTER_SIZE];
    raw[0x1c] = 15;
    raw[0x32] = 3;
    let mut member = SaveCharacter::parse(&raw);
    assert_eq!(member.level, 3);
    member.level = 7;
    let saved = member.to_bytes();
    assert_eq!((saved[0x1c], saved[0x32]), (15, 7));
}

#[test]
fn temple_timers_roundtrip_and_clear_without_touching_skill_points() {
    let mut raw = [0; CHARACTER_SIZE];
    raw[CONDITIONS_OFFSET..CONDITIONS_OFFSET + 8].copy_from_slice(&368640_i64.to_le_bytes());
    let mut c = SaveCharacter::parse(&raw);
    c.skill_points = 19;
    assert_eq!(c.condition_mask(), 1);
    assert_eq!(c.healing_factor(1), 2);
    assert_eq!(c.healing_factor(0), 1);
    assert_eq!(c.healing_factor(1 << 14), 5);
    assert_eq!(c.healing_factor(1 << 16), 10);
    c.clear_conditions();
    let restored = SaveCharacter::parse(&c.to_bytes());
    assert_eq!(restored.condition_mask(), 0);
    assert_eq!(restored.skill_points, 19);
}

const CONDITIONS_OFFSET: usize = 0x1380;
const CONDITION_COUNT: usize = 17;

/// MM6.exe 0x482d30 reads the priority table at 0x4c276c.
/// The final value is the healthy sentinel, not a condition bit.
pub fn primary_condition(mask: u32) -> usize {
    [16, 15, 14, 13, 2, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 1, 0]
        .into_iter()
        .find(|&i| mask & (1u32 << i) != 0)
        .unwrap_or(CONDITION_COUNT)
}
const DEAD: usize = 14;
const STONE: usize = 15;
const ERADICATED: usize = 16;

impl SaveCharacter {
    fn condition_timer(&self, index: usize) -> i64 {
        let start = CONDITIONS_OFFSET + index * 8;
        i64::from_le_bytes(self.raw[start..start + 8].try_into().unwrap())
    }
    pub fn condition_mask(&self) -> u32 {
        (0..CONDITION_COUNT)
            .filter(|&i| self.condition_timer(i) != 0)
            .fold(0, |mask, i| mask | (1 << i))
    }
    /// EVT Add and Set refresh the onset even if the condition was already present.
    /// Subtract clears one slot. CondMain clears the full 36-dword block.
    pub fn apply_evt_condition(&mut self, mask: &mut u32, var: crate::enums::EvtVariable, subtract: bool, ticks: u64) {
        use crate::enums::EvtVariable as V;
        if var == V::COND_MAIN {
            if !subtract {
                self.raw[CONDITIONS_OFFSET..SKILL_POINTS_OFFSET].fill(0);
                *mask = 0;
            }
        } else if (V::COND_CURSED.0..V::COND_MAIN.0).contains(&var.0) {
            let slot = usize::from(var.0 - V::COND_CURSED.0);
            let at = CONDITIONS_OFFSET + 8 * slot;
            let onset = if subtract { 0 } else { ticks.max(1) };
            self.raw[at..at + 8].copy_from_slice(&onset.to_le_bytes());
            if subtract {
                *mask &= !(1 << slot)
            } else {
                *mask |= 1 << slot
            }
        }
    }

    pub fn clear_conditions(&mut self) {
        self.raw[CONDITIONS_OFFSET..CONDITIONS_OFFSET + 8 * CONDITION_COUNT].fill(0);
    }
    /// MM6 0x49e910. Only active conditions contribute. An EVT condition
    /// without a saved timer starts at the minimum price.
    pub fn healing_factor(&self, mask: u32) -> i32 {
        const TICKS_PER_DAY: i64 = 24 * 60 * 256;
        let active = |i: usize| mask & (1u32 << i) != 0;
        let factor = |i| ((self.condition_timer(i).max(0) / TICKS_PER_DAY) % 7) as i32 + 1;
        for i in [ERADICATED, STONE, DEAD] {
            if active(i) {
                return factor(i) * if i == ERADICATED { 10 } else { 5 };
            }
        }
        (0..DEAD).filter(|&i| active(i)).map(factor).max().unwrap_or(1)
    }
    pub fn level_bonus(&self) -> i16 {
        i16::from_le_bytes(self.raw[LEVEL_OFFSET + 2..LEVEL_OFFSET + 4].try_into().unwrap())
    }
    pub fn vitals_bonus(&self) -> (i8, i8) {
        (self.raw[0x1578] as i8, self.raw[0x157a] as i8)
    }
    pub fn reset_progression(&mut self) {
        self.clear_beacons();
        for id in GUILD_AWARDS {
            self.raw[AWARDS_OFFSET + usize::from(id / 8)] &= !(0x80 >> (id % 8));
        }
        self.clear_conditions();
        self.raw[LEVEL_OFFSET + 2..LEVEL_OFFSET + 4].fill(0);
        self.raw[0x1578] = 0;
        self.raw[0x157a] = 0;
        self.stat_bonuses.fill(0);
        self.skill_points = 0;
        self.experience = 0;
        self.recovery_delay = 0;
    }
}

#[test]
fn guild_award_is_a_per_character_msb_first_bit() {
    let mut c = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
    c.grant_guild_award(64);
    assert_eq!(c.to_bytes()[0x87], 0x80);
    assert!(c.has_guild_award(64));
    assert!(c.has_award(64));
    assert!(!c.has_award(88));
    assert!(!c.has_guild_award(65));
    c.grant_guild_award(80);
    c.reset_progression();
    assert!(!c.has_guild_award(64));
    assert!(!c.has_guild_award(80));
}

const GUILD_AWARDS: std::ops::RangeInclusive<u8> = 64..=80;
const AWARDS_OFFSET: usize = 0x7f;
impl SaveCharacter {
    pub fn has_award(&self, id: u16) -> bool {
        id < 88 && self.raw[AWARDS_OFFSET + usize::from(id / 8)] & (0x80 >> (id % 8)) != 0
    }
    pub fn has_guild_award(&self, id: u8) -> bool {
        GUILD_AWARDS.contains(&id) && self.raw[AWARDS_OFFSET + usize::from(id / 8)] & (0x80 >> (id % 8)) != 0
    }
    pub(super) fn grant_death_award(&mut self) {
        const ID: usize = 82;
        self.raw[AWARDS_OFFSET + ID / 8] |= 0x80 >> (ID % 8);
    }
    pub fn grant_guild_award(&mut self, id: u8) {
        if GUILD_AWARDS.contains(&id) {
            self.raw[AWARDS_OFFSET + usize::from(id / 8)] |= 0x80 >> (id % 8);
        }
    }
}

#[test]
fn spell_flags_and_quick_spell_roundtrip() {
    let mut c = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
    c.skills[13] = 1;
    c.initialize_spells();
    assert_eq!(c.spell_page(), Some(1));
    assert!(c.knows_spell(12));
    assert!(!c.knows_spell(11));
    assert!(!c.set_ready_spell(13));
    assert!(c.set_ready_spell(12));
    let mut saved = SaveCharacter::parse(&c.to_bytes());
    assert_eq!(saved.ready_spell(), 12);
    assert!(saved.set_ready_spell(0));
    assert_eq!(saved.ready_spell(), 0);
}

const SPELL_FLAGS: usize = 0xbf;
const SPELL_PAGE: usize = 0x152e;
const READY_SPELL: usize = 0x152f;
pub const SCHOOLS: usize = 9;
pub const PER_SCHOOL: usize = 11;
const FIRST_MAGIC: usize = 12;
impl SaveCharacter {
    pub fn school_skill(&self, page: usize) -> u8 {
        if page < SCHOOLS {
            self.skills[FIRST_MAGIC + page]
        } else {
            0
        }
    }
    pub fn spell_page(&self) -> Option<usize> {
        let page = self.raw[SPELL_PAGE] as usize;
        if self.school_skill(page) != 0 {
            Some(page)
        } else {
            (0..SCHOOLS).find(|&p| self.school_skill(p) != 0)
        }
    }
    pub fn select_school(&mut self, page: usize) -> bool {
        if self.school_skill(page) == 0 {
            return false;
        }
        self.raw[SPELL_PAGE] = page as u8;
        true
    }
    pub(super) fn learn_spell(&mut self, id: usize) {
        self.raw[SPELL_FLAGS + id - 1] = 1;
        self.select_school((id - 1) / PER_SCHOOL);
    }
    pub fn knows_spell(&self, id: usize) -> bool {
        (1..=PER_SCHOOL * SCHOOLS).contains(&id) && self.raw[SPELL_FLAGS + id - 1] != 0
    }
    pub fn ready_spell(&self) -> usize {
        self.raw[READY_SPELL] as usize
    }
    pub fn set_ready_spell(&mut self, id: usize) -> bool {
        if id != 0 && (!self.knows_spell(id) || self.school_skill((id - 1) / PER_SCHOOL) == 0) {
            return false;
        }
        self.raw[READY_SPELL] = id as u8;
        true
    }
    /// The initial spell of each starting school is at 0xbf + page * 11.
    pub fn initialize_spells(&mut self) {
        self.raw[SPELL_FLAGS..SPELL_FLAGS + PER_SCHOOL * SCHOOLS].fill(0);
        self.raw[READY_SPELL] = 0;
        self.raw[SPELL_PAGE] = 0;
        for page in 0..SCHOOLS {
            if self.school_skill(page) != 0 {
                self.raw[SPELL_FLAGS + page * PER_SCHOOL] = 1;
            }
        }
        self.raw[SPELL_PAGE] = self.spell_page().unwrap_or_default() as u8;
    }
}

#[test]
fn action_conditions_match_mm6() {
    for index in 0..CONDITION_COUNT {
        assert_eq!(can_act(1 << index), !matches!(index, 2 | 12..=16));
    }
}
/// Sleep, paralysis, unconsciousness, death, stone and eradication (MM6 0x4876e0).
pub fn can_act(conditions: u32) -> bool {
    conditions & ((1 << 2) | (0b11111 << 12)) == 0
}
pub const RECOVERY_PER_SECOND: f32 = crate::utils::time::TICKS_PER_REAL_SECOND as f32;
/// MM6.exe 0x42a254 (melee) and 0x425d15 (missiles and spells).
/// Real-time costs use 60 units per second, saved counters use 128 ticks.
pub fn realtime_recovery(cost: i16) -> i16 {
    (i32::from(cost) * crate::utils::time::TICKS_PER_REAL_SECOND as i32 / 60).clamp(0, i32::from(i16::MAX)) as i16
}

#[test]
fn realtime_cost_truncates_after_conversion() {
    assert_eq!([0, 30, 60, 92, 100].map(realtime_recovery), [0, 64, 128, 196, 213]);
}

pub const PASS_RECOVERY: i16 = 100;

#[test]
fn cure_only_removes_recent_matching_conditions() {
    let mut raw = [0; CHARACTER_SIZE];
    for (i, minute) in [5_i64, 14, 12].into_iter().enumerate() {
        let start = CONDITIONS_OFFSET + 8 * i;
        raw[start..start + 8].copy_from_slice(&(minute * 256).to_le_bytes());
    }
    let mut c = SaveCharacter::parse(&raw);
    let mut conditions = c.condition_mask();
    c.cure_at_tick(&mut conditions, 3, 15 * 256, 3);
    assert_eq!(conditions, 5);
    assert_eq!(SaveCharacter::parse(&c.to_bytes()).condition_mask(), 5);
}

impl SaveCharacter {
    /// 0x484840 requires onset strictly after the cutoff, even within a minute.
    pub fn cure_at_tick(&mut self, conditions: &mut u32, mask: u32, now_ticks: u64, limit_minutes: u64) {
        use crate::utils::time::TICKS_PER_MINUTE;
        for i in 0..CONDITION_COUNT {
            let bit = 1 << i;
            if *conditions & mask & bit == 0 {
                continue;
            }
            let start = self.condition_timer(i).max(0) as u64;
            // EVT-only transient conditions need not have party.bin timestamps.
            if start != 0 && now_ticks.saturating_sub(start) >= limit_minutes.saturating_mul(TICKS_PER_MINUTE) {
                continue;
            }
            *conditions &= !bit;
            let offset = CONDITIONS_OFFSET + i * 8;
            self.raw[offset..offset + 8].fill(0);
        }
    }
    pub fn can_receive_healing(mask: u32) -> bool {
        mask & ((1 << DEAD) | (1 << STONE) | (1 << ERADICATED)) == 0
    }
    pub fn wake_from_unconsciousness(&mut self, conditions: &mut u32) {
        *conditions &= !(1 << 13);
        let at = CONDITIONS_OFFSET + 8 * 13;
        self.raw[at..at + 8].fill(0);
    }
}

impl SaveCharacter {
    /// Preserve existing onset times. EVT may have changed a condition bit
    /// without writing its corresponding party.bin timer.
    pub fn sync_conditions(&mut self, mask: u32, now_minutes: u64) {
        self.sync_conditions_at_tick(mask, now_minutes.saturating_mul(crate::utils::time::TICKS_PER_MINUTE));
    }

    pub(super) fn sync_conditions_at_tick(&mut self, mask: u32, ticks: u64) {
        for i in 0..CONDITION_COUNT {
            let present = mask & (1 << i) != 0;
            if present != (self.condition_timer(i) != 0) {
                let at = CONDITIONS_OFFSET + 8 * i;
                let start = if present {
                    ticks.clamp(1, i64::MAX as u64) as i64
                } else {
                    0
                };
                self.raw[at..at + 8].copy_from_slice(&start.to_le_bytes());
            }
        }
    }
}

#[test]
fn promotion_awards_are_independent_and_survive_serialization() {
    let mut c = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
    assert!(c.update_award(54, true));
    assert!(!c.update_award(54, true));
    assert!(c.update_award(55, true));
    assert!(c.update_award(54, false));
    assert!(!c.update_award(88, true));
    let saved = SaveCharacter::parse(&c.to_bytes());
    assert!(!saved.has_award(54) && saved.has_award(55));
}
impl SaveCharacter {
    pub fn update_award(&mut self, id: u16, on: bool) -> bool {
        if id >= 88 || self.has_award(id) == on {
            return false;
        }
        self.raw[AWARDS_OFFSET + usize::from(id / 8)] ^= 0x80 >> (id % 8);
        true
    }
}

// MM6.exe 0x44016E, 0x440CDB, 0x4417E7 and 0x442656 index this
// block directly, MSB first. The next combat fields begin at +0x1570.
fn player_bit(id: i32) -> Option<(usize, u8)> {
    let n = usize::try_from(id).ok()?;
    (n < 0x40 * 8).then(|| (0x1530 + n / 8, 0x80 >> (n % 8)))
}

impl SaveCharacter {
    pub fn has_player_bit(&self, id: i32) -> bool {
        player_bit(id).is_some_and(|(at, mask)| self.raw[at] & mask != 0)
    }
    pub fn set_player_bit(&mut self, id: i32, on: bool) {
        if let Some((at, mask)) = player_bit(id) {
            if on {
                self.raw[at] |= mask;
            } else {
                self.raw[at] &= !mask;
            }
        }
    }
}

#[test]
fn player_bits_use_zero_based_msb_numbering() {
    let mut c = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
    for n in [-1, 0, 1, 7, 8, 41, 511, 512] {
        c.set_player_bit(n, true);
    }
    let bytes = c.to_bytes();
    assert_eq!(&bytes[0x1530..0x1532], &[0xc1, 0x80]);
    assert_eq!(bytes[0x1535], 0x40);
    assert_eq!(&bytes[0x156f..0x1571], &[1, 0]);
    let mut loaded = SaveCharacter::parse(&bytes);
    loaded.set_player_bit(1, false);
    assert!(!loaded.has_player_bit(1));
    assert!(loaded.has_player_bit(0) && loaded.has_player_bit(7));
    assert!(!loaded.has_player_bit(-1) && !loaded.has_player_bit(512));
}

#[test]
fn electrical_and_cold_resistances_use_native_pairs() {
    let mut c = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
    c.resistances = [1, 2, 3, 4, 5];
    c.resistance_bonuses = [6, 7, 8, 9, 10];
    let bytes = c.to_bytes();
    assert_eq!(&bytes[0x1258..0x1260], &[3, 0, 8, 0, 2, 0, 7, 0]);
    let restored = SaveCharacter::parse(&bytes);
    assert_eq!(restored.resistances, c.resistances);
    assert_eq!(restored.resistance_bonuses, c.resistance_bonuses);
}
