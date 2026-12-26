// ── Calendar constants ─────────────────────────────────────────────────────────

pub const MINS_PER_HOUR: u64 = 60;
pub const HOURS_PER_DAY: u64 = 24;
pub const MINS_PER_DAY: u64 = MINS_PER_HOUR * HOURS_PER_DAY;

const DAYS_PER_MONTH: u64 = 28;
const DAYS_PER_YEAR: u64 = 12 * DAYS_PER_MONTH;
const EPOCH: u32 = 1000;
const CAMPAIGN_YEAR: u32 = 1165;
const TICKS_PER_MINUTE: u64 = 256;
const TICKS_PER_SECOND: u64 = 128;
pub const SECS_PER_GAME_MINUTE: f64 = TICKS_PER_MINUTE as f64 / TICKS_PER_SECOND as f64;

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
// Jan 1, Year 1000 is defined as Monday.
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

/// Helper for calendar math given total minutes since epoch (midnight, Jan 1, 1000).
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

pub fn date(total_minutes: u64) -> (u32, u32, u32) {
    let days = total_minutes / MINS_PER_DAY;
    (
        EPOCH.saturating_add(u32::try_from(days / DAYS_PER_YEAR).unwrap_or(u32::MAX)),
        (days % DAYS_PER_YEAR / DAYS_PER_MONTH) as u32 + 1,
        (days % DAYS_PER_MONTH) as u32 + 1,
    )
}

/// Convert native zero-based months and days to the runtime timeline.
pub fn calendar_minutes(year: u32, month_0: u32, day_0: u32, hour: u32, minute: u32) -> u64 {
    let days =
        u64::from(year.saturating_sub(EPOCH)) * DAYS_PER_YEAR + u64::from(month_0) * DAYS_PER_MONTH + u64::from(day_0);
    days * MINS_PER_DAY + u64::from(hour) * MINS_PER_HOUR + u64::from(minute)
}

/// Native playing time starts at midnight on 1 January 1165.
pub fn save_minutes(ticks: i64) -> u64 {
    calendar_minutes(CAMPAIGN_YEAR, 0, 0, 0, 0) + ticks.max(0) as u64 / TICKS_PER_MINUTE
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

#[test]
fn mm6_calendar_boundaries() {
    assert_eq!(date(28 * MINS_PER_DAY), (1000, 2, 1));
    assert_eq!(date(336 * MINS_PER_DAY), (1001, 1, 1));
}

/// Elapsed ticks since the native campaign epoch. Preserve the sub-minute
/// remainder so repeated saves do not reset timed effects or the clock.
pub fn campaign_ticks(minutes: u64, fraction: f64) -> Option<i64> {
    let whole = minutes.checked_sub(save_minutes(0))?.checked_mul(TICKS_PER_MINUTE)?;
    let remainder = (fraction * TICKS_PER_MINUTE as f64).floor() as u64;
    i64::try_from(whole.checked_add(remainder)?).ok()
}
pub fn minute_fraction(ticks: i64) -> f64 {
    (ticks.max(0) as u64 % TICKS_PER_MINUTE) as f64 / TICKS_PER_MINUTE as f64
}
