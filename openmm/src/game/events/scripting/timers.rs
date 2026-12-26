//! Schedule EVT marker continuations against the same clock as rest and travel.
use super::EventQueue;
use crate::game::{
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
}

struct Deadline {
    id: u16,
    entry: usize,
    next: u64,
    period: u64,
}

impl MapTimers {
    fn schedule(&mut self, evt: &EvtFile, now: u64) {
        self.pending.clear();
        self.last = now;
        for (&id, steps) in &evt.events {
            for (index, step) in steps.iter().enumerate() {
                let GameEvent::OnTimer(EvtTimer {
                    year,
                    month,
                    week,
                    hour,
                    minute,
                    second,
                    interval_half_minutes: half_minutes,
                    ..
                }) = step.event
                else {
                    continue;
                };
                if index + 1 >= steps.len() {
                    continue;
                }
                let (period, next) = if half_minutes != 0 {
                    let period = u64::from(half_minutes) * (TICKS_PER_MINUTE / 2);
                    (period, now + period)
                } else {
                    if hour >= 24 || minute >= 60 || second >= 60 {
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
                    let next = now - now % period + offset;
                    (period, if next <= now { next + period } else { next })
                };
                self.pending.push(Deadline {
                    id,
                    entry: index + 1,
                    period,
                    next,
                });
            }
        }
        self.pending.sort_unstable_by_key(|t| (t.id, t.entry));
    }

    fn advance(&mut self, evt: &EvtFile, now: u64, queue: &mut EventQueue) {
        if now < self.last {
            self.schedule(evt, now);
            return;
        }
        self.last = now;
        for t in &mut self.pending {
            if now < t.next {
                continue;
            }
            // A rest can cross hundreds of intervals. Resume each script once
            // and keep its phase instead of replaying every missed missile.
            t.next += ((now - t.next) / t.period + 1) * t.period;
            queue.push_from(t.id, evt, t.entry);
        }
    }
}

pub(super) fn register(mut timers: ResMut<MapTimers>, map: Option<Res<MapEvents>>, clock: Option<Res<GameTime>>) {
    timers.pending.clear();
    if let (Some(evt), Some(clock)) = (map.as_deref().and_then(|m| m.evt.as_ref()), clock) {
        timers.schedule(evt, clock.ticks());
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
    timers.schedule(&cd1, 17);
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
    timers.schedule(&d04, noon - 1);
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
    timers.schedule(&evt, 0);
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
