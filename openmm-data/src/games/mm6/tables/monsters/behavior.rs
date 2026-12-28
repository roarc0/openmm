//! Decisions common to MM6's real-time and turn-mode monster loops.
use super::combat::Combat;
/// 0x432550 groups the three variants of a monster together. Three
/// peaceful peasant families also respond to one another across EVT groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Faction(u16);
impl Faction {
    pub(super) fn from_id(id: u16) -> Option<Self> {
        Some(Self(match id.checked_sub(1)? / 3 {
            40 | 41 | 44 => 40,
            family => family,
        }))
    }
    pub fn civilian(self) -> bool {
        self.0 == 40
    }
    pub fn responds_to(self, victim: Self, delta: [u32; 3]) -> bool {
        self == victim && crate::utils::approximate_distance(delta) < 4096
    }
}

#[test]
fn faction_alert_boundaries() {
    let family = |id| Faction::from_id(id).unwrap();
    assert_eq!(Faction::from_id(0), None);
    for id in [121, 123, 124, 126, 133, 135] {
        assert!(family(id).responds_to(family(121), [4095, 0, 0]));
        assert!(!family(id).responds_to(family(121), [4096, 0, 0]));
        assert!(!family(id).responds_to(family(121), [3072, 3072, 0]));
    }
    for id in [120, 127, 132, 136] {
        assert_ne!(family(id), family(121));
    }
    assert_eq!(family(1), family(3));
    assert_ne!(family(3), family(4));
}
pub const MELEE: f32 = 307.2;
pub const PURSUIT: f32 = 5120.;
/// Set when the party strikes an actor already in flight (0x40375A).
pub const STAND_GROUND: u32 = 0x20000;
pub const FLEE_RANGE: f32 = 10240.;
pub const MISSILE_HOLD: f32 = 1024.;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Temperament {
    #[default]
    Normal,
    Aggress,
    Wimp,
    Suicidal,
}
impl Temperament {
    /// Decode the AI Type column of MONSTERS.TXT, including abbreviated values.
    pub fn from_table(name: &str) -> Self {
        match name.as_bytes().first().map(u8::to_ascii_lowercase) {
            Some(b'w') => Self::Wimp,
            Some(b's') => Self::Suicidal,
            Some(b'n') | None => Self::Normal,
            _ => Self::Aggress,
        }
    }
    /// 0x4020B7 and 0x40755E use strictly less than the threshold.
    pub fn flees(self, hp: i16, max: i16, distance: f32, attributes: u32) -> bool {
        let percent = match self {
            Self::Wimp => 40,
            Self::Normal => 20,
            Self::Aggress => 10,
            Self::Suicidal => 0,
        };
        attributes & STAND_GROUND == 0
            && distance < FLEE_RANGE
            && hp > 0
            && i32::from(hp) * 100 < i32::from(max) * percent
    }
}

pub fn patrol(kind: &str) -> f32 {
    match kind.as_bytes().first().map(u8::to_ascii_lowercase) {
        Some(b's') => 1024.,
        Some(b'm') => 2560.,
        Some(b'l') => 5120.,
        Some(b'g') => 0.,
        _ => 10240.,
    }
}

/// MM6.exe 0x4608F9 indoors and 0x4616DB outdoors. Walking actors
/// in pursuit or flight double the integer speed after Slow is applied.
pub fn realtime_speed(speed: u16, slow: bool, running: bool) -> u16 {
    let walk = if slow { speed / 2 } else { speed };
    walk.saturating_mul(if running { 2 } else { 1 }).min(1000)
}

#[test]
fn realtime_stride_applies_slow_before_running_and_capping() {
    assert_eq!(realtime_speed(161, false, false), 161);
    assert_eq!(realtime_speed(161, true, true), 160);
    assert_eq!(realtime_speed(600, false, true), 1000);
    assert_eq!(realtime_speed(600, true, true), 600);
}

pub fn recovery(ticks: u16, turns: bool, slow: bool) -> f32 {
    let base = f64::from(ticks) * if slow { 2. } else { 1. };
    let scaled = if turns { base } else { (base * (128. / 60.)).trunc() };
    scaled as f32 / crate::save::character::RECOVERY_PER_SECOND
}

// The numeric values in Pref are counts, not class mask bits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Preference(pub u8);
impl Preference {
    pub fn parse(raw: &str) -> Self {
        let mut mask = 0;
        for c in raw.bytes() {
            if let Some(bit) = b"KPADCSMF".iter().position(|&b| b == c.to_ascii_uppercase()) {
                mask |= 1 << bit;
            }
        }
        Self(mask)
    }
    /// 0x4219b0 scans bits in ascending order, choosing from the first
    /// non-empty set. Fall back to the full eligible party.
    pub fn target(self, members: [(u8, u8, u32); 4], roll: u64) -> Option<usize> {
        let available = members.map(|(_, _, flags)| flags & (0x1f << 12) == 0);
        let mut candidates = available;
        for (bit, value) in [0, 9, 12, 15, 3, 6, 0, 1].into_iter().enumerate() {
            if self.0 & (1 << bit) == 0 {
                continue;
            }
            let matches =
                std::array::from_fn(|i| available[i] && (if bit < 6 { members[i].0 } else { members[i].1 }) == value);
            if matches.contains(&true) {
                candidates = matches;
                break;
            }
        }
        let count = candidates.iter().filter(|v| **v).count();
        (count != 0).then(|| (0..4).filter(|&i| candidates[i]).nth(roll as usize % count).unwrap())
    }
}
impl Combat {
    pub fn can_attack_at_range(self) -> bool {
        self.spell.is_some()
            || self.primary_missile()
            || matches!(self.secondary, Some(super::combat::Attack::Projectile(_)))
    }
    /// Real-time state 3 (0x403F4A) and state 13 (0x404343) add
    /// the action length. State 2 and state 12 start recovery immediately.
    pub fn realtime_delay(self, choice: super::combat::Choice, base: f32, action: f32) -> f32 {
        use super::combat::Choice;
        match choice {
            Choice::Spell => base + action,
            Choice::Primary if self.primary_missile() => base + action,
            _ => base,
        }
    }

    pub fn primary_missile(self) -> bool {
        matches!(self.primary, Some(super::combat::Attack::Projectile(_)))
    }
}

#[test]
fn native_thresholds_and_preference_order() {
    for (ai, boundary) in [
        (Temperament::Wimp, 40),
        (Temperament::Normal, 20),
        (Temperament::Aggress, 10),
    ] {
        assert!(ai.flees(boundary - 1, 100, 10239., 0));
        assert!(!ai.flees(boundary, 100, 0., 0));
        assert!(!ai.flees(1, 100, 10240., 0));
        assert!(!ai.flees(1, 100, 0., 0x20000));
    }
    assert!(!Temperament::Suicidal.flees(1, 100, 10., 0));
    let mut party = [(3, 1, 0), (9, 0, 0), (15, 0, 0), (0, 1, 0)];
    let pref = Preference::parse("P,C");
    assert_eq!(pref.target(party, 0), Some(1));
    party[1].2 = 1 << 12;
    assert_eq!(pref.target(party, 0), Some(0));
    assert_eq!(Preference::parse("M").target(party, 0), Some(2));
    assert_eq!(Preference::parse("F").target(party, 1), Some(3));
    assert_eq!(Preference::parse("2"), Preference(0));
    assert_eq!(pref.target([(0, 0, 1 << 13); 4], 0), None);
    assert_eq!(recovery(90, false, false), 1.5);
    assert_eq!(recovery(90, true, true), 180. / 128.);
}

// Turn engine 0x405859, 0x405acb, 0x405b48, 0x4061de and 0x40672e.
pub const MOVE_TICKS: u16 = 64;
pub const ACTION_TICKS: u16 = 100;
pub fn initiative(roll: u64) -> u16 {
    1 + 2 * ((roll % 99) / 33) as u16
}
pub fn opening_delays(recoveries: [Option<i16>; 4]) -> [i16; 4] {
    let mut order = [0, 1, 2, 3];
    // 0x405B61 exchanges each faster candidate immediately. A stable sort
    // produces a different order when a faster member displaces a tied one.
    order.sort_by_key(|&i| recoveries[i].is_none());
    let count = recoveries.iter().flatten().count();
    for i in 0..count {
        for j in i + 1..count {
            if recoveries[order[j]] < recoveries[order[i]] {
                order.swap(i, j);
            }
        }
    }
    let mut delays = [0; 4];
    for (rank, i) in order.into_iter().enumerate() {
        if recoveries[i].is_some() {
            delays[i] = 2 + rank as i16;
        }
    }
    delays
}
#[test]
fn opening_order_skips_ineligible_members() {
    assert_eq!([0, 32, 33, 65, 66, 98].map(initiative), [1, 1, 3, 3, 5, 5]);
    assert_eq!(opening_delays([Some(90), Some(90), Some(60), None]), [4, 3, 2, 0]);
    assert_eq!(opening_delays([Some(90); 4]), [2, 3, 4, 5]);
    assert_eq!(opening_delays([Some(98), None, Some(56), Some(56)]), [4, 0, 2, 3]);
}

#[test]
fn mage_cast_includes_action_length_in_realtime_recovery() {
    use super::combat::Choice;
    let profile = Combat::default();
    let base = recovery(100, false, false);
    let action = 96. / 128.;
    // OUTE3 native readback at action tick 75 had 234 ticks remaining.
    assert_eq!(profile.realtime_delay(Choice::Spell, base, action) * 128. - 75., 234.);
    for choice in [Choice::Primary, Choice::Secondary] {
        assert_eq!(profile.realtime_delay(choice, base, action) * 128., 213.);
    }
}

const ANGLE_UNIT: f64 = std::f64::consts::TAU / 2048.;

// 0x445080 narrows the tangent search six times, then scans the
// interior of the remaining interval. Even a 45-degree angle returns 255.
fn turn_angle(x: i32, y: i32) -> usize {
    static TANGENT: std::sync::LazyLock<[i64; 512]> =
        std::sync::LazyLock::new(|| std::array::from_fn(|i| ((i as f64 * ANGLE_UNIT).tan() * 65536.).round() as i64));
    let dx = i64::from(x).abs();
    let dy = i64::from(y).abs();
    if dx <= dy >> 15 {
        return if y > 0 { 512 } else { 1536 };
    }
    if y == 0 {
        return if x > 0 { 0 } else { 1024 };
    }
    let slope = (dy << 16) / dx;
    let (mut low, mut high) = (0, 512);
    for _ in 0..6 {
        let mid = (low + high) / 2;
        if slope > TANGENT[mid] {
            low = mid;
        } else {
            high = mid;
        }
    }
    let angle = (low + 1..high - 1).find(|&i| slope < TANGENT[i]).unwrap_or(high - 1);
    match (x > 0, y > 0) {
        (true, true) => angle,
        (true, false) => 2048 - angle,
        (false, true) => 1024 - angle,
        (false, false) => 1024 + angle,
    }
}

/// Unobstructed displacement in native XYZ, before map collision. Indoor
/// 0x4608F9/0x460C87 and outdoor 0x4616DB/0x461AF8 use the same arithmetic.
pub fn turn_stride(speed: u16, slow: bool, running: bool, ticks: u16, direction: [f32; 3]) -> [i32; 3] {
    let speed = if slow { speed / 2 } else { speed };
    // Keep the single-precision multiplier but truncate the extended product.
    let speed = (f64::from(speed) * if running { 2. } else { 1. } * f64::from(f32::from_bits(0x3fd55555))) as i32;
    let [x, y, z] = direction.map(f64::from);
    if x == 0. && y == 0. && z == 0. {
        return [0; 3];
    }
    let yaw = turn_angle(x.round() as i32, y.round() as i32) as f64 * ANGLE_UNIT;
    let pitch = turn_angle(x.hypot(y) as i32, z.round() as i32) as f64 * ANGLE_UNIT;
    let velocity = [yaw.cos(), yaw.sin(), pitch.sin()]
        .map(|component| (speed.min(1000) * (component * 65536.).round() as i32) >> 16);
    let length = super::combat::combat_distance(velocity.map(i32::unsigned_abs), 0) as i32 | 1;
    let reciprocal = 65536 / length;
    let step = (length * i32::from(ticks)) >> 7;
    velocity.map(|v| ((i64::from(v * reciprocal) * i64::from(step)) >> 16) as i32)
}

#[test]
fn native_four_tick_pursuit_distances() {
    for (x, y, yaw) in [
        (1, 1, 255),
        (3, 2, 191),
        (4, 1, 79),
        (7, 3, 132),
        (100, 1, 4),
        (1, 100, 509),
        (30, 17, 169),
        (5, -1, 1983),
        (-7, 1, 977),
    ] {
        assert_eq!(turn_angle(x, y), yaw);
    }
    let stride = |speed, slow, x, y| turn_stride(speed, slow, true, 4, [x, y, 0.]);
    assert_eq!(stride(150, false, 1., 0.), [14, 0, 0]);
    assert_eq!(stride(150, false, -1., 0.), [-15, 0, 0]);
    assert_eq!(stride(150, false, 1., 1.), [10, 10, 0]);
    assert_eq!(stride(150, false, 3., 2.), [12, 8, 0]);
    assert_eq!(stride(150, false, 5., -1.), [14, -3, 0]);
    assert_eq!(stride(150, false, -7., 1.), [-15, 2, 0]);
    assert_eq!(stride(151, true, 1., 0.), [6, 0, 0]);
    assert_eq!(stride(400, false, 1., 0.), [30, 0, 0]);
    assert_eq!(stride(100, false, 1., 0.), [9, 0, 0]);
}
