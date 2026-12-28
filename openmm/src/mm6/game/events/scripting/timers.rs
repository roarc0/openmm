//! Schedule EVT marker continuations against the same clock as rest and travel.
use super::EventQueue;
use crate::mm6::game::{
    events::events::MapEvents,
    state::GameTime,
    ui::{UiMode, UiState},
};
use bevy::prelude::*;
use openmm_data::{
    EvtFile,
    evt::{EvtTimer, GameEvent},
    utils::time::{DAYS_PER_MONTH, MINS_PER_DAY, MONTHS_PER_YEAR, TICKS_PER_MINUTE},
};

#[derive(Default, Resource)]
pub(super) struct MapTimers {
    pending: Vec<Deadline>,
    last: u64,
    map: Option<String>,
}

struct Deadline {
    id: u16,
    entry: usize,
    next: u64,
    period: u64,
    relative: bool,
}

impl MapTimers {
    fn schedule(&mut self, evt: &EvtFile, now: u64, previous: Option<u64>) {
        self.pending.clear();
        self.last = now;
        for (&id, steps) in &evt.events {
            for (index, step) in steps.iter().enumerate() {
                let (timer, refill) = match step.event {
                    GameEvent::OnTimer(timer) => (timer, false),
                    GameEvent::OnLongTimer(timer) => (timer, true),
                    _ => continue,
                };
                let EvtTimer {
                    year,
                    month,
                    week,
                    hour,
                    minute,
                    second,
                    interval_half_minutes: half_minutes,
                    ..
                } = timer;
                if index + 1 >= steps.len() {
                    continue;
                }
                let (period, next) = if half_minutes != 0 {
                    let period = u64::from(half_minutes) * (TICKS_PER_MINUTE / 2);
                    (period, now + period)
                } else {
                    if minute >= 60 || second >= 60 {
                        warn!("Unsupported EVT clock for event {id}: {hour}:{minute}:{second}");
                        continue;
                    }
                    let days = if year != 0 {
                        DAYS_PER_MONTH * MONTHS_PER_YEAR
                    } else if month != 0 {
                        DAYS_PER_MONTH
                    } else if week != 0 {
                        7
                    } else {
                        1
                    };
                    let period = days * MINS_PER_DAY * TICKS_PER_MINUTE;
                    let offset =
                        (u64::from(hour) * 3600 + u64::from(minute) * 60 + u64::from(second)) * TICKS_PER_MINUTE / 60;
                    // 0x439BB6 tests whole days even for monthly/weekly timers.
                    // A zero deadline is due on the first update.
                    let day = MINS_PER_DAY * TICKS_PER_MINUTE;
                    let next = if refill && previous.is_none_or(|last| last == 0 || now.saturating_sub(last) >= day) {
                        0
                    } else if hour >= 24 {
                        // 0x439aa8 zero-extends the hour. The daily branch at
                        // 0x439ce0 adds it to tomorrow, even beyond one day.
                        now - now % day + day + offset
                    } else if refill {
                        if days == 1 {
                            now - now % day + day + offset
                        } else {
                            now + period
                        }
                    } else {
                        let next = now - now % period + offset;
                        if next <= now { next + period } else { next }
                    };
                    (period, next)
                };
                self.pending.push(Deadline {
                    id,
                    entry: index + 1,
                    period,
                    relative: half_minutes != 0,
                    next,
                });
            }
        }
        self.pending.sort_unstable_by_key(|t| (t.id, t.entry));
    }

    fn advance(&mut self, evt: &EvtFile, now: u64, queue: &mut EventQueue) {
        if now < self.last {
            self.schedule(evt, now, Some(now));
            return;
        }
        self.last = now;
        for t in &mut self.pending {
            if now < t.next {
                continue;
            }
            // 0x43E919 reloads the full countdown before dispatching once,
            // even after a rest. Calendar events stay anchored to their date.
            if t.relative {
                t.next = now + t.period;
            } else {
                t.next += ((now - t.next) / t.period + 1) * t.period;
            }
            queue.push_from(t.id, evt, t.entry);
        }
    }
}

pub(super) fn leave(
    mut timers: ResMut<MapTimers>,
    clock: Option<Res<GameTime>>,
    mut world: ResMut<crate::mm6::game::state::WorldState>,
) {
    if let (Some(key), Some(clock)) = (timers.map.take(), clock) {
        world.game_vars.last_visit.insert(key, clock.ticks());
    }
}
pub(super) fn register(
    current: Option<Res<crate::mm6::game::map::CurrentMap>>,
    world: Res<crate::mm6::game::state::WorldState>,
    mut timers: ResMut<MapTimers>,
    map: Option<Res<MapEvents>>,
    clock: Option<Res<GameTime>>,
) {
    timers.map = current.map(|m| m.0.to_string());
    timers.pending.clear();
    if let (Some(evt), Some(clock)) = (map.as_deref().and_then(|m| m.evt.as_ref()), clock) {
        let previous = timers
            .map
            .as_ref()
            .and_then(|k| world.game_vars.last_visit.get(k))
            .copied();
        timers.schedule(evt, clock.ticks(), previous);
    }
}

pub(super) fn update(
    mut timers: ResMut<MapTimers>,
    map: Option<Res<MapEvents>>,
    clock: Option<Res<GameTime>>,
    ui: Res<UiState>,
    mut queue: ResMut<EventQueue>,
) {
    let (Some(evt), Some(clock)) = (map.as_deref().and_then(|m| m.evt.as_ref()), clock) else {
        return;
    };
    if timers.pending.is_empty() || clock.is_paused() || ui.mode != UiMode::World {
        return;
    }
    timers.advance(evt, clock.ticks(), &mut queue);
}

#[test]
#[ignore = "uses the installed CD1 and D04 event scripts"]
fn trap_clock_resumes_after_marker_once_across_rest_and_map_changes() {
    let assets = openmm_data::Assets::new(openmm_data::get_data_path()).unwrap();
    let cd1 = EvtFile::parse(&assets, "cd1").unwrap();
    let mut timers = MapTimers::default();
    let mut queue = EventQueue::default();
    let period = 10 * TICKS_PER_MINUTE;
    timers.schedule(&cd1, 17, None);
    timers.advance(&cd1, 17 + period - 1, &mut queue);
    assert!(queue.pop().is_none());
    for cycles in [1, 49, 50] {
        let now = 17 + cycles * period;
        timers.advance(&cd1, now, &mut queue);
        timers.advance(&cd1, now, &mut queue);
        let seq = queue.pop().unwrap();
        assert_eq!(seq.event_id, Some(70));
        assert!(matches!(seq.steps[seq.entry].event, GameEvent::CastSpell { .. }));
        assert!(queue.pop().is_none());
    }
    let d04 = EvtFile::parse(&assets, "d04").unwrap();
    let noon = 720 * TICKS_PER_MINUTE;
    timers.schedule(&d04, noon - 1, Some(noon - 1));
    timers.advance(&d04, noon, &mut queue);
    assert_eq!(queue.pop().unwrap().event_id, Some(56));
    timers.advance(&d04, noon + period, &mut queue);
    assert!(queue.pop().is_none());
}

#[test]
fn simultaneous_deadlines_keep_each_script_and_rewind_rearms_them() {
    use openmm_data::evt::EvtStep;
    let steps = vec![
        EvtStep {
            step: 0,
            event: GameEvent::OnTimer(EvtTimer {
                year: 0,
                month: 0,
                week: 0,
                hour: 0,
                minute: 0,
                second: 0,
                interval_half_minutes: 1,
                reserved: 0,
            }),
        },
        EvtStep {
            step: 1,
            event: GameEvent::Exit,
        },
    ];
    let evt = EvtFile {
        events: [(9, steps.clone()), (2, steps)].into(),
    };
    let mut timers = MapTimers::default();
    let mut queue = EventQueue::default();
    timers.schedule(&evt, 0, None);
    for now in [128, 256, 128] {
        if now < timers.last {
            timers.advance(&evt, 0, &mut queue);
        }
        timers.advance(&evt, now - 1, &mut queue);
        assert!(queue.pop().is_none());
        timers.advance(&evt, now, &mut queue);
        for id in [2, 9] {
            let seq = queue.pop().unwrap();
            assert_eq!(seq.event_id, Some(id));
            assert_eq!(seq.entry, 1);
        }
        assert!(queue.pop().is_none());
    }
}

#[test]
#[ignore = "uses the installed MM6 map archives"]
fn all_refill_timers_check_previous_visit_and_resume_once() {
    let assets = openmm_data::Assets::new(openmm_data::get_data_path()).unwrap();
    let day = MINS_PER_DAY * TICKS_PER_MINUTE;
    let now = day * 5 + 17;
    let mut total = 0;
    for file in assets.files_in("games").unwrap() {
        let name = file.to_lowercase();
        let Some((stem, "odm" | "blv")) = name.rsplit_once('.') else {
            continue;
        };
        let mut evt = EvtFile::parse(&assets, stem).unwrap();
        evt.events
            .retain(|_, steps| steps.iter().any(|s| matches!(s.event, GameEvent::OnLongTimer(_))));
        total += evt.events.len();
        for (last, due) in [
            (None, true),
            (Some(now - day), true),
            (Some(now - day + 1), false),
            (Some(now), false),
        ] {
            let mut timers = MapTimers::default();
            let mut queue = EventQueue::default();
            timers.schedule(&evt, now, last);
            timers.advance(&evt, now, &mut queue);
            timers.advance(&evt, now, &mut queue);
            let mut count = 0;
            while let Some(seq) = queue.pop() {
                assert!(matches!(seq.steps[seq.entry - 1].event, GameEvent::OnLongTimer(_)));
                count += 1;
            }
            assert_eq!(count, if due { evt.events.len() } else { 0 }, "{stem}");
        }
    }
    assert_eq!(total, 23);
}

#[test]
#[ignore = "installed Temple of the Sun script"]
fn t4_extended_hours_start_after_the_next_midnight() {
    let assets = openmm_data::Assets::new(openmm_data::get_data_path()).unwrap();
    let evt = EvtFile::parse(&assets, "t4").unwrap();
    let mut timers = MapTimers::default();
    let hour = 60 * TICKS_PER_MINUTE;
    timers.schedule(&evt, 9 * hour, None);
    for (id, hours) in [(16, 88), (17, 208), (18, 244)] {
        let t = timers.pending.iter().find(|t| t.id == id).unwrap();
        assert_eq!((t.entry, t.next, t.period), (1, (24 + hours) * hour, 24 * hour));
    }
}

#[test]
#[ignore = "installed Abandoned Temple event script"]
fn temple_timer_runs_without_interaction_and_restarts_after_a_skip() {
    let assets = openmm_data::Assets::new(openmm_data::get_data_path()).unwrap();
    let evt = EvtFile::parse(&assets, "d02").unwrap();
    let mut timers = MapTimers::default();
    let mut queue = EventQueue::default();
    let period = 5 * TICKS_PER_MINUTE;
    timers.schedule(&evt, 0, None);
    let mut check = |now, due| {
        timers.advance(&evt, now, &mut queue);
        if due {
            let seq = queue.pop().unwrap();
            assert_eq!(seq.event_id, Some(30));
            assert_eq!(seq.entry, 1);
            let casts = &seq.steps[seq.entry..];
            assert_eq!(casts.len(), 4);
            assert!(casts.iter().all(|s| matches!(
                s.event,
                GameEvent::CastSpell {
                    spell_id: 15,
                    skill_level: 10,
                    skill_mastery: 0,
                    ..
                }
            )));
        }
        assert!(queue.pop().is_none());
    };
    check(period - 1, false);
    check(period, true);
    check(2 * period, true);
    let late = 9 * period + period / 2;
    check(late, true);
    check(10 * period, false);
    check(late + period, true);
}
