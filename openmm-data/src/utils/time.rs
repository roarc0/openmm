// ── Calendar constants ─────────────────────────────────────────────────────────

pub const MINS_PER_HOUR: u64 = 60;
pub const HOURS_PER_DAY: u64 = 24;
pub const MINS_PER_DAY: u64 = MINS_PER_HOUR * HOURS_PER_DAY;

// MM6 0x450305 and 0x45031a. Every month has exactly four weeks.
pub const EPOCH: u32 = 1165;
pub const DAYS_PER_MONTH: u64 = 28;
pub const MONTHS_PER_YEAR: u64 = 12;
pub const TICKS_PER_MINUTE: u64 = 256;
/// MM6 0x420ec0 converts GetTickCount milliseconds to 128 Hz ticks.
/// 0x4880a0 adds these to the saved party clock in ordinary play.
pub const TICKS_PER_REAL_SECOND: u64 = 128;

#[test]
fn mm6_calendar_and_party_clock_agree() {
    assert_eq!(date(28 * MINS_PER_DAY), (1165, 2, 1));
    assert_eq!(date(336 * MINS_PER_DAY), (1166, 1, 1));
    assert_eq!(from_calendar(1173, 7, 9, 9, 59), 4166519);
}

pub const MONTH_NAMES: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];
pub const MONTH_NAMES_FULL: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
// Jan 1, Year 1165 is defined as Monday.
pub const DAY_NAMES: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

pub fn to_12_hour(hour: u32) -> (u32, &'static str) {
    match hour {
        0 => (12, "am"),
        1..=11 => (hour, "am"),
        12 => (12, "pm"),
        _ => (hour - 12, "pm"),
    }
}

/// Helper for calendar math given total minutes since epoch (midnight, Jan 1, 1165).
pub fn minute(total_minutes: u64) -> u32 {
    (total_minutes % MINS_PER_HOUR) as u32
}

pub fn hour(total_minutes: u64) -> u32 {
    ((total_minutes / MINS_PER_HOUR) % HOURS_PER_DAY) as u32
}

pub fn day_of_week(total_minutes: u64) -> u32 {
    let total_days = total_minutes / MINS_PER_DAY;
    (total_days % 7) as u32
}

/// Calendar fields in party.bin use zero-based months and days.
pub fn from_calendar(year: u32, month: u32, day: u32, hour: u32, minute: u32) -> u64 {
    let months = u64::from(year.saturating_sub(EPOCH)) * MONTHS_PER_YEAR + u64::from(month);
    (months * DAYS_PER_MONTH + u64::from(day)) * MINS_PER_DAY + u64::from(hour) * MINS_PER_HOUR + u64::from(minute)
}

pub fn date(total_minutes: u64) -> (u32, u32, u32) {
    let days = total_minutes / MINS_PER_DAY;
    let months = days / DAYS_PER_MONTH;
    (
        EPOCH.saturating_add((months / MONTHS_PER_YEAR) as u32),
        (months % MONTHS_PER_YEAR) as u32 + 1,
        (days % DAYS_PER_MONTH) as u32 + 1,
    )
}

/// Time-of-day greeting word for the given hour (0–23).
///
/// - 5–11  → "morning"
/// - 12–17 → "day"
/// - 18–21 → "evening"
/// - 22–4  → "night"
pub fn time_of_day_word(hour: u32) -> &'static str {
    match hour {
        5..=11 => "morning",
        12..=17 => "day",
        18..=21 => "evening",
        _ => "night",
    }
}

pub fn format(total_minutes: u64) -> String {
    let (y, m, d) = date(total_minutes);
    let dow = DAY_NAMES[day_of_week(total_minutes) as usize];
    let month_name = MONTH_NAMES[(m - 1) as usize];
    let (h12, ampm) = to_12_hour(hour(total_minutes));
    format!(
        "{} {} {} {} {}:{:02}{}",
        dow,
        month_name,
        d,
        y,
        h12,
        minute(total_minutes),
        ampm
    )
}

pub fn format_full(total_minutes: u64) -> String {
    let (y, m, d) = date(total_minutes);
    let dow = DAY_NAMES[day_of_week(total_minutes) as usize];
    let month_name = MONTH_NAMES_FULL[(m - 1) as usize];
    let (h12, ampm) = to_12_hour(hour(total_minutes));
    format!(
        "{}:{:02} {} {} {} {} {}",
        h12,
        minute(total_minutes),
        ampm,
        dow,
        d,
        month_name,
        y
    )
}

/// MM6 0x47b910 blends night and day over one hour at either end of
/// the outdoor sun interval (0x47bfe0). Input is a fraction of a day.
pub fn daylight(day_fraction: f32) -> f32 {
    let hour = day_fraction * HOURS_PER_DAY as f32;
    (hour - DAWN).min(NIGHT - hour).clamp(0.0, 1.0)
}

const DAWN: f32 = 5.0;
const NIGHT: f32 = 21.0;

/// Normalized sun path with the zenith at midday.
pub fn sun_progress(day_fraction: f32) -> f32 {
    let hour = day_fraction * HOURS_PER_DAY as f32;
    let noon = HOURS_PER_DAY as f32 / 2.0;
    if hour < noon {
        0.5 * ((hour - DAWN) / (noon - DAWN)).clamp(0., 1.)
    } else {
        0.5 + 0.5 * ((hour - noon) / (NIGHT - noon)).clamp(0., 1.)
    }
}

#[test]
fn outdoor_light_follows_mm6_twilight_hours() {
    for (hour, expected) in [
        (0., 0.),
        (5., 0.),
        (5.5, 0.5),
        (6., 1.),
        (12., 1.),
        (18., 1.),
        (20., 1.),
        (20.5, 0.5),
        (21., 0.),
        (23., 0.),
    ] {
        assert!((daylight(hour / 24.) - expected).abs() < 0.00001);
    }
    assert_eq!(sun_progress(5. / 24.), 0.);
    assert_eq!(sun_progress(0.5), 0.5);
    assert_eq!(sun_progress(21. / 24.), 1.);
}

/// Whole game minutes since the start of 1165.
pub fn save_minutes(ticks: i64) -> u64 {
    ticks.max(0) as u64 / TICKS_PER_MINUTE
}

/// RGB endpoints of MM6's outdoor sky ramp, before 16-bit pixel packing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SkyColors {
    day: [[u8; 3]; 2],
    night: [[u8; 3]; 2],
}

impl Default for SkyColors {
    fn default() -> Self {
        // Original unmodified values, also available on installs with LODs only.
        Self {
            day: [[81, 121, 236], [153, 193, 237]],
            night: [[0; 3], [11, 41, 129]],
        }
    }
}

impl SkyColors {
    /// 0x457ff8..0x45803f writes four triplets. Check the destination of
    /// each immediate store before trusting the values in a local executable.
    pub(crate) fn read(exe: &[u8]) -> Option<Self> {
        let read = |offset: usize, first: u32| -> Option<[u8; 3]> {
            let mut rgb = [0; 3];
            for (i, c) in rgb.iter_mut().enumerate() {
                let start = offset + 7 * i;
                let op = exe.get(start..start + 7)?;
                if op[..2] != [0xc6, 0x05] || op[2..6] != (first + i as u32).to_le_bytes() {
                    return None;
                }
                *c = op[6];
            }
            Some(rgb)
        };
        // EAX is cleared at 0x457f80. Three stores of AL set the night zenith.
        if exe.get(0x58022..0x58031)?
            != [
                0xa2, 0x7e, 0x97, 0x62, 0, 0xa2, 0x7f, 0x97, 0x62, 0, 0xa2, 0x80, 0x97, 0x62, 0,
            ]
        {
            return None;
        }
        Some(Self {
            day: [read(0x57ff8, 0x629778)?, read(0x5800d, 0x62977b)?],
            night: [[0; 3], read(0x58031, 0x629781)?],
        })
    }

    /// 0x46e9f0 blends RGB bytes by whole minutes before building the ramp.
    pub fn at(self, daylight: f32) -> [[u8; 3]; 2] {
        let light = (daylight.clamp(0., 1.) * 60.).round() as i32;
        std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                let night = self.night[i][j] as i32;
                let day = self.day[i][j] as i32;
                ((night * (60 - light) + day * light) / 60) as u8
            })
        })
    }
}

#[test]
#[ignore = "requires installed MM6.exe"]
fn installed_classic_sky_colors() {
    let Some(assets) = crate::test_lod() else { return };
    let Some(path) = crate::utils::find_path_case_insensitive(assets.game_dir().parent().unwrap(), "MM6.exe") else {
        return;
    };
    let exe = std::fs::read(path).unwrap();
    let colors = SkyColors::read(&exe).unwrap();
    assert_eq!(colors, SkyColors::default());
    assert_eq!(colors.at(0.5), [[40, 60, 118], [82, 117, 183]]);
    assert_eq!(SkyColors::read(&exe[..0x58031]), None);
}

/// 0x40eda8 indexes the 28 days of the month at 0x4bc1dc.
/// The rising and falling halves share the same five labels and textures.
pub fn moon_phase(minutes: u64) -> usize {
    const PHASE: [usize; 28] = [
        0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 3, 3, 3, 3, 2, 2, 2, 1, 1, 1, 1,
    ];
    PHASE[(date(minutes).2 - 1) as usize]
}

#[test]
#[ignore = "requires installed MM6 executable"]
fn installed_calendar_moon_cycle() {
    let path = std::path::PathBuf::from(crate::get_data_path());
    let Some(exe) = crate::utils::find_path_case_insensitive(path.parent().unwrap(), "MM6.exe") else {
        return;
    };
    let data = std::fs::read(exe).unwrap();
    for day in 0..56 {
        assert_eq!(
            moon_phase(day * MINS_PER_DAY),
            usize::from(data[0xbc1dc + day as usize % 28])
        );
    }
}
