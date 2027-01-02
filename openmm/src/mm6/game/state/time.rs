use bevy::prelude::*;

use crate::mm6::GameState;
use crate::mm6::screens::PropertySource;
use openmm_data::{save::rest::fatigue::next_check, utils::time};

// ── Time scale ────────────────────────────────────────────────────────────────

/// Shared by all graphics profiles. Rest, travel and saves use calendar time directly.
const SECS_PER_GAME_MINUTE: f64 = time::TICKS_PER_MINUTE as f64 / time::TICKS_PER_REAL_SECOND as f64;

// ── Resource ──────────────────────────────────────────────────────────────────

/// Authoritative in-game clock.
///
/// Runs at two real seconds per game minute. A full 24-hour game day passes
/// in 48 real minutes. Turn combat advances by fixed movement and recovery
/// ticks. The clock pauses in menus and while selecting actions, or via the
/// console commands `time stop` / `time start`.
///
/// **Epoch:** midnight, 1 January, Year 1165 (Monday).
/// **Default start:** 9:00am, 1 January, Year 1165.
#[derive(Resource, Clone)]
pub struct GameTime {
    /// Real seconds accumulated while the game clock is running.
    elapsed_secs: f64,
    /// Starting offset in game minutes from the epoch (midnight, Jan 1, Year 1165).
    start_minute: u64,
    /// Explicit pause flag — set by console `time stop` / `time start`.
    paused: bool,
    slept: bool,
    /// First unprocessed 03:00 crossing. Loading a clock never replays previous days.
    pending_check: Option<u64>,
    /// Equipment passes not yet applied, and the minute of the last one.
    worn_steps: u64,
    worn_at: u64,
}

impl GameTime {
    /// Explicitly pause or resume the clock (`time stop` / `time start`).
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// Whether the clock is explicitly paused.
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    pub(crate) fn finish_sleep(&mut self) {
        self.slept = true;
    }
    pub(crate) fn take_sleep(&mut self) -> bool {
        std::mem::take(&mut self.slept)
    }
    pub(crate) fn advance_minutes(&mut self, minutes: u32) {
        self.advance_seconds(f64::from(minutes) * SECS_PER_GAME_MINUTE);
    }

    /// Paid journeys, training and inn rooms include sleep.
    pub(crate) fn advance_rested(&mut self, minutes: u32) {
        self.elapsed_secs += f64::from(minutes) * SECS_PER_GAME_MINUTE;
        self.pending_check = None;
        self.worn_steps = 0;
    }

    pub(crate) fn advance_turn(&mut self) {
        if !self.paused {
            // MM6.exe 0x40673C adds 426.666... to the integer clock and truncates.
            self.advance_seconds(426. / time::TICKS_PER_REAL_SECOND as f64);
        }
    }

    fn advance_seconds(&mut self, seconds: f64) {
        let before = self.total_minutes();
        self.elapsed_secs = (self.elapsed_secs + seconds).max(-(self.start_minute as f64) * SECS_PER_GAME_MINUTE);
        let after = self.total_minutes();
        if after < before {
            self.pending_check = None;
            self.worn_steps = 0;
            self.worn_at = after;
        } else if after > before {
            // MM6.exe 0x4879F0 runs one pass per clock update once five minutes
            // have elapsed, then restarts the interval. Long jumps do not stack.
            if after >= self.worn_at + 5 {
                self.worn_steps += 1;
                self.worn_at = after;
            }
            let at = next_check(before);
            if at <= after {
                self.pending_check.get_or_insert(at);
            }
        }
    }

    pub(crate) fn take_worn_steps(&mut self) -> u64 {
        std::mem::take(&mut self.worn_steps)
    }
    pub(crate) fn fatigue_due(&self) -> bool {
        self.pending_check.is_some()
    }

    pub(crate) fn take_fatigue_checks(&mut self) -> impl Iterator<Item = u64> + use<> {
        let end = self.total_minutes();
        self.pending_check
            .take()
            .into_iter()
            .flat_map(move |first| (first..=end).step_by(time::MINS_PER_DAY as usize))
    }

    /// Move within the current calendar day without changing pause state.
    pub(crate) fn set_clock(&mut self, value: &str) -> bool {
        let Some((h, m)) = value.split_once(':') else {
            return false;
        };
        if !(1..=2).contains(&h.len()) || m.len() != 2 || !h.bytes().chain(m.bytes()).all(|b| b.is_ascii_digit()) {
            return false;
        }
        let (Ok(hour), Ok(minute)) = (h.parse::<u64>(), m.parse::<u64>()) else {
            return false;
        };
        if hour >= time::HOURS_PER_DAY || minute >= time::MINS_PER_HOUR {
            return false;
        }
        self.start_minute =
            self.total_minutes() / time::MINS_PER_DAY * time::MINS_PER_DAY + hour * time::MINS_PER_HOUR + minute;
        self.elapsed_secs = 0.0;
        self.pending_check = None;
        self.worn_steps = 0;
        self.worn_at = self.start_minute;
        true
    }

    /// Adjust by signed in-game hours (console `time add <hours>`), stopping at the epoch.
    pub fn advance_hours(&mut self, hours: f32) {
        if hours.is_finite() {
            self.advance_seconds(hours as f64 * 60.0 * SECS_PER_GAME_MINUTE);
        }
    }

    /// Total in-game minutes since the epoch.
    pub fn total_minutes(&self) -> u64 {
        self.fractional_minutes() as u64
    }

    pub(crate) fn ticks(&self) -> u64 {
        (self.fractional_minutes() * time::TICKS_PER_MINUTE as f64) as u64
    }

    pub(crate) fn from_ticks(ticks: u64) -> Self {
        Self {
            start_minute: ticks / time::TICKS_PER_MINUTE,
            elapsed_secs: (ticks % time::TICKS_PER_MINUTE) as f64 * SECS_PER_GAME_MINUTE
                / time::TICKS_PER_MINUTE as f64,
            slept: false,
            paused: false,
            pending_check: None,
            worn_steps: 0,
            worn_at: ticks / time::TICKS_PER_MINUTE,
        }
    }

    fn fractional_minutes(&self) -> f64 {
        self.start_minute as f64 + self.elapsed_secs / SECS_PER_GAME_MINUTE
    }

    /// Ten lighting samples per real second for smooth sun movement.
    pub(crate) fn lighting_time(&self) -> f32 {
        let minutes = self.fractional_minutes() % time::MINS_PER_DAY as f64;
        let samples = 10.0 * SECS_PER_GAME_MINUTE;
        ((minutes * samples).floor() / (samples * time::MINS_PER_DAY as f64)) as f32
    }

    /// Minute within the current hour (0–59).
    pub fn minute(&self) -> u32 {
        time::minute(self.total_minutes())
    }

    /// Hour of the day in 24-hour time (0–23).
    pub fn hour(&self) -> u32 {
        time::hour(self.total_minutes())
    }

    /// Day of week index — 0 = Monday, 6 = Sunday.
    pub fn day_of_week(&self) -> u32 {
        time::day_of_week(self.total_minutes())
    }

    /// Calendar date as `(year, month, day)`, all 1-indexed.
    pub fn calendar_date(&self) -> (u32, u32, u32) {
        time::date(self.total_minutes())
    }

    /// Time of day in [0, 1]: 0.0 = midnight, 0.25 = 6am, 0.5 = noon, 0.75 = 6pm.
    /// Used by the lighting and sky systems.
    ///
    /// Computed from fractional seconds (not integer minutes) so the sun and
    /// shadows move smoothly between game-minute ticks.
    pub fn time_of_day(&self) -> f32 {
        let total_mins_f = self.fractional_minutes();
        let mins_per_day = time::MINS_PER_DAY as f64;
        ((total_mins_f % mins_per_day) / mins_per_day) as f32
    }

    /// Format the current date and time, e.g. `"Monday Jan 1 1165 9:00am"`.
    pub fn format_datetime(&self) -> String {
        time::format(self.total_minutes())
    }

    /// Format the current date and time in full, e.g. `"9:00 am Monday 1 January 1165"`.
    pub fn format_full(&self) -> String {
        time::format_full(self.total_minutes())
    }

    /// Create GameTime from MM6 calendar fields.
    /// `month_0` is 0-indexed (0=Jan), `day_0` is 0-indexed (from party.bin).
    /// Epoch: midnight Jan 1, Year 1165.
    #[cfg(test)]
    pub fn from_calendar(year: u32, month_0: u32, day_0: u32, hour: u32, minute: u32) -> Self {
        let total_minutes = time::from_calendar(year, month_0, day_0, hour, minute);
        Self {
            start_minute: total_minutes,
            elapsed_secs: 0.0,
            slept: false,
            paused: false,
            pending_check: None,
            worn_steps: 0,
            worn_at: total_minutes,
        }
    }

    /// Export calendar fields (0-indexed month/day) for saving back to party.bin.
    /// Returns `(year, month_0, day_0, hour, minute)`.
    #[cfg(test)]
    pub fn to_calendar(&self) -> (u32, u32, u32, u32, u32) {
        let total = self.total_minutes();
        let day_minutes = (total % 1440) as u32;
        let hour = day_minutes / 60;
        let minute = day_minutes % 60;
        // date() returns 1-indexed month and day
        let (year, month_1, day_1) = time::date(total);
        (year, month_1 - 1, day_1 - 1, hour, minute)
    }
}

impl PropertySource for GameTime {
    fn source_name(&self) -> &str {
        "time"
    }

    fn resolve(&self, path: &str) -> Option<String> {
        let (year, month, day) = self.calendar_date();
        let hour24 = self.hour();
        let minute = self.minute();
        let hour12 = match hour24 % 12 {
            0 => 12,
            h => h,
        };
        let ampm = if hour24 < 12 { "am" } else { "pm" };

        match path {
            "" | "current" => Some(self.format_datetime()),
            "full" => Some(self.format_full()),
            "year" => Some(year.to_string()),
            "month" => Some(month.to_string()),
            "day" => Some(day.to_string()),
            "hour" => Some(hour24.to_string()),
            "minute" => Some(minute.to_string()),
            "rest_sky" => Some(format!("{:03}", openmm_data::save::rest::sky_frame(hour24, minute))),
            "rest_clock" => Some(format!("{hour12}:{minute:02} {ampm}")),
            "hour_ampm" => Some(format!("{}:{:02}{}", hour12, minute, ampm)),
            _ => None,
        }
    }
}

impl Default for GameTime {
    fn default() -> Self {
        Self {
            elapsed_secs: 0.0,
            start_minute: 9 * time::MINS_PER_HOUR, // 9:00am
            slept: false,
            paused: false,
            pending_check: None,
            worn_steps: 0,
            worn_at: 9 * time::MINS_PER_HOUR,
        }
    }
}

// ── Plugin ────────────────────────────────────────────────────────────────────

pub struct GameTimePlugin;

impl Plugin for GameTimePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<GameTime>().add_systems(
            Update,
            (
                advance_game_time
                    .run_if(crate::mm6::game::ui::is_world_mode)
                    .run_if(in_state(GameState::Game)),
                crate::mm6::game::events::rest::fatigue::update
                    .after(advance_game_time)
                    .after(crate::mm6::game::events::rest::handle)
                    .after(crate::mm6::game::events::houses::handle)
                    .run_if(in_state(GameState::Game)),
                update_time_registry
                    .after(crate::mm6::game::events::rest::handle)
                    .after(advance_game_time)
                    .run_if(in_state(GameState::Game)),
            ),
        );
    }
}

/// System to sync GameTime into the global PropertyRegistry.
fn update_time_registry(
    game_time: Res<GameTime>,
    mut registry: ResMut<crate::mm6::screens::PropertyRegistry>,
    mut last_minute: Local<Option<u64>>,
) {
    // All public clock bindings have at most minute precision.
    let minute = game_time.total_minutes();
    if *last_minute == Some(minute) && !registry.is_added() {
        return;
    }
    *last_minute = Some(minute);
    registry.register(Box::new(game_time.clone()));
}

/// Advance the game clock at MM6’s real-time rate.
/// Does not run when `UiMode` is not `World` (menus, dialogue, etc.) or when
/// the clock is explicitly paused via `GameTime::set_paused`. `--time-scale`
/// speeds it up for testing.
pub(crate) fn advance_game_time(
    time: Res<Time>,
    cfg: Option<Res<crate::system::config::GameConfig>>,
    mut game_time: ResMut<GameTime>,
) {
    if !game_time.paused {
        game_time.advance_seconds(time.delta_secs_f64() * cfg.map_or(1., |c| f64::from(c.time_scale)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worn_ticks_skip_loaded_history() {
        let mut clock = GameTime::from_ticks(4 * time::TICKS_PER_MINUTE);
        clock.advance_minutes(4);
        assert_eq!(clock.take_worn_steps(), 0);
        clock.advance_minutes(1);
        assert_eq!(clock.take_worn_steps(), 1);
        clock.advance_minutes(480);
        assert_eq!(clock.take_worn_steps(), 1);
        assert_eq!(clock.take_worn_steps(), 0);
        assert_eq!(GameTime::from_ticks(clock.ticks()).take_worn_steps(), 0);
    }
    #[test]
    fn fatigue_follows_elapsed_time_once_and_never_replays_a_loaded_clock() {
        let mut clock = GameTime::from_calendar(1165, 0, 0, 2, 59);
        clock.advance_seconds(1.99);
        assert!(!clock.fatigue_due());
        clock.advance_seconds(0.02);
        assert!(clock.fatigue_due());
        assert!(!GameTime::from_ticks(clock.ticks()).fatigue_due());
        clock.advance_hours(48.);
        assert_eq!(clock.take_fatigue_checks().collect::<Vec<_>>(), [180, 1620, 3060]);
        assert!(!clock.fatigue_due());
        clock.advance_rested(7 * 1440);
        assert!(!clock.fatigue_due());
        clock.advance_hours(-6.);
        assert!(!clock.fatigue_due());
    }

    #[test]
    fn native_real_time_preserves_half_minutes_and_calendar_jumps() {
        let mut clock = GameTime::from_ticks(0);
        clock.elapsed_secs = 1.;
        assert_eq!((clock.total_minutes(), clock.ticks()), (0, 128));
        let mut resumed = GameTime::from_ticks(clock.ticks());
        resumed.elapsed_secs += 1.;
        assert_eq!((resumed.total_minutes(), resumed.ticks()), (1, 256));
        resumed.advance_minutes(59);
        assert_eq!(resumed.ticks(), 15360);
        resumed.advance_hours(23.);
        assert_eq!(resumed.ticks(), 368640);
        assert_eq!(resumed.time_of_day(), 0.);
        clock.elapsed_secs = 48. * 60.;
        assert_eq!(clock.ticks(), resumed.ticks());
    }

    #[test]
    fn lighting_updates_ten_times_per_second_and_tracks_clock_jumps() {
        let mut clock = GameTime::default();
        let mut samples = Vec::new();
        for frame in 0..120 {
            clock.elapsed_secs = frame as f64 / 120.0;
            samples.push(clock.lighting_time());
        }
        samples.dedup();
        assert_eq!(samples.len(), 10);
        clock.elapsed_secs = 0.0;
        clock.advance_hours(15.0);
        assert_eq!(clock.lighting_time(), 0.0);
    }

    #[test]
    fn rewinding_keeps_the_calendar_and_sun_in_sync() {
        let mut clock = GameTime::from_calendar(1165, 0, 1, 1, 0);
        clock.advance_hours(-2.0);
        assert_eq!(clock.to_calendar(), (1165, 0, 0, 23, 0));
        assert_eq!(clock.time_of_day(), 23.0 / 24.0);
        clock.advance_hours(-24.0);
        assert_eq!(clock.total_minutes(), 0);
        assert_eq!(clock.time_of_day(), 0.0);
        clock.advance_hours(f32::NAN);
        assert_eq!(clock.time_of_day(), 0.0);
    }

    #[test]
    fn hud_clock_only_changes_on_a_new_minute() {
        use crate::mm6::screens::PropertyRegistry;
        let mut app = App::new();
        app.init_resource::<GameTime>()
            .init_resource::<PropertyRegistry>()
            .add_systems(Update, update_time_registry);
        app.update();
        let initial = app.world().resource_ref::<PropertyRegistry>().last_changed();
        app.world_mut().resource_mut::<GameTime>().elapsed_secs += 0.5;
        app.update();
        assert_eq!(app.world().resource_ref::<PropertyRegistry>().last_changed(), initial);
        app.world_mut().resource_mut::<GameTime>().advance_hours(2.0);
        app.update();
        assert_eq!(
            app.world()
                .resource::<PropertyRegistry>()
                .resolve("time.hour")
                .as_deref(),
            Some("11")
        );
    }

    #[test]
    fn waiting_does_not_dispatch_sleep_events() {
        let mut clock = GameTime::default();
        clock.advance_minutes(5);
        assert!(!clock.take_sleep());
        clock.finish_sleep();
        assert!(clock.take_sleep());
        assert!(!clock.take_sleep());
    }
    #[test]
    fn from_calendar_default_matches() {
        // existing Default starts at 9:00am Jan 1 Year 1165
        let default = GameTime::default();
        let from_cal = GameTime::from_calendar(1165, 0, 0, 9, 0);
        assert_eq!(default.total_minutes(), from_cal.total_minutes());
    }

    #[test]
    fn to_calendar_roundtrip() {
        let gt = GameTime::from_calendar(1168, 5, 14, 15, 30);
        let (year, month_0, day_0, hour, minute) = gt.to_calendar();
        assert_eq!(year, 1168);
        assert_eq!(month_0, 5);
        assert_eq!(day_0, 14);
        assert_eq!(hour, 15);
        assert_eq!(minute, 30);
    }

    #[test]
    fn from_calendar_epoch() {
        let gt = GameTime::from_calendar(1165, 0, 0, 0, 0);
        assert_eq!(gt.total_minutes(), 0);
        assert_eq!(gt.hour(), 0);
        assert_eq!(gt.minute(), 0);
    }

    #[test]
    fn to_calendar_epoch() {
        let gt = GameTime::from_calendar(1165, 0, 0, 0, 0);
        let (year, month_0, day_0, hour, minute) = gt.to_calendar();
        assert_eq!((year, month_0, day_0, hour, minute), (1165, 0, 0, 0, 0));
    }

    #[test]
    fn roundtrip_many_values() {
        // test several dates round-trip through from_calendar -> to_calendar
        for &(y, m, d, h, min) in &[
            (1165, 0, 0, 0, 0),
            (1165, 0, 0, 9, 0),
            (1165, 11, 27, 23, 59),
            (1166, 0, 0, 9, 0),
            (1200, 6, 15, 12, 30),
        ] {
            let gt = GameTime::from_calendar(y, m, d, h, min);
            let (ry, rm, rd, rh, rmin) = gt.to_calendar();
            assert_eq!(
                (ry, rm, rd, rh, rmin),
                (y, m, d, h, min),
                "roundtrip failed for ({y}, {m}, {d}, {h}, {min})"
            );
        }
    }

    #[test]
    fn property_source_exposes_exact_calendar_fields() {
        // 0-indexed month/day input -> Jan 1, 1165 9:05am
        let gt = GameTime::from_calendar(1165, 0, 0, 9, 5);
        assert_eq!(gt.resolve("year").as_deref(), Some("1165"));
        assert_eq!(gt.resolve("month").as_deref(), Some("1"));
        assert_eq!(gt.resolve("day").as_deref(), Some("1"));
        assert_eq!(gt.resolve("hour").as_deref(), Some("9"));
        assert_eq!(gt.resolve("minute").as_deref(), Some("5"));
        assert_eq!(gt.resolve("hour_ampm").as_deref(), Some("9:05am"));
    }
}
