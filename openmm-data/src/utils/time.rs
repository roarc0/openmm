// ── Calendar constants ─────────────────────────────────────────────────────────

pub const MINS_PER_HOUR: u64 = 60;
pub const HOURS_PER_DAY: u64 = 24;
pub const MINS_PER_DAY: u64 = MINS_PER_HOUR * HOURS_PER_DAY;

// MM6 0x450305 and 0x45031a. Every month has exactly four weeks.
pub const EPOCH: u32 = 1165;
pub const DAYS_PER_MONTH: u64 = 28;
pub const MONTHS_PER_YEAR: u64 = 12;
pub const TICKS_PER_MINUTE: u64 = 256;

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
