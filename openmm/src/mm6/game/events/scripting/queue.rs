use std::collections::VecDeque;

use openmm_data::evt::{EvtFile, EvtStep, GameEvent};

/// An event sequence — a list of steps from one event_id, executed as a script.
#[derive(Clone, Default)]
pub(crate) struct EventSequence {
    /// A recalled pose is absolute. EVT moves use zero for omitted axes.
    pub beacon: bool,
    /// Recovery from death never saves. Paid transport already saved before rest.
    pub skip_autosave: bool,
    pub origin: Option<bevy::prelude::Vec3>,
    pub decoration: Option<usize>,
    pub event_id: Option<u16>,
    pub steps: Vec<EvtStep>,
    pub entry: usize,
}

/// Queue of event sequences waiting to be processed.
/// Each sequence is executed in full (with control flow) in one frame.
#[derive(bevy::prelude::Resource, Default)]
pub struct EventQueue {
    sequences: VecDeque<EventSequence>,
    dialogue: Option<EventSequence>,
    pub(super) waiting: Option<super::prompt::Continuation>,
    pub(super) resumed: Option<super::prompt::Continuation>,
}

impl EventQueue {
    /// Enqueue all steps for a given event_id from the EvtFile as a single sequence.
    pub fn push_all(&mut self, event_id: u16, evt: &EvtFile) {
        self.push_from(event_id, evt, 0);
    }

    pub(crate) fn push_interaction(
        &mut self,
        id: u16,
        decoration: Option<usize>,
        evt: &EvtFile,
        point: bevy::prelude::Vec3,
    ) {
        if let Some(steps) = evt.events.get(&id).filter(|s| !s.is_empty()) {
            self.sequences.push_back(EventSequence {
                event_id: Some(id),
                origin: Some(point),
                decoration,
                steps: steps.clone(),
                entry: 0,
                ..Default::default()
            });
        }
    }

    /// Pop the next sequence from the front.
    pub(crate) fn pop(&mut self) -> Option<EventSequence> {
        self.sequences.pop_front()
    }

    /// Enqueue a single synthesized event (not from an EvtFile).
    pub fn push_single(&mut self, event: GameEvent) {
        self.push_command(event, EventSequence::default());
    }

    pub(crate) fn push_without_autosave(&mut self, movement: GameEvent) {
        self.push_command(
            movement,
            EventSequence {
                skip_autosave: true,
                ..Default::default()
            },
        );
    }

    pub(crate) fn push_beacon(&mut self, movement: GameEvent) {
        self.push_command(
            movement,
            EventSequence {
                beacon: true,
                ..Default::default()
            },
        );
    }

    fn push_command(&mut self, event: GameEvent, mut sequence: EventSequence) {
        sequence.steps.push(EvtStep { step: 0, event });
        self.sequences.push_back(sequence);
    }

    /// Keep the full script. A lifecycle entry can jump to an earlier label.
    pub fn push_from(&mut self, event_id: u16, evt: &EvtFile, entry: usize) {
        if let Some(steps) = evt.events.get(&event_id)
            && entry < steps.len()
        {
            self.sequences.push_back(EventSequence {
                event_id: Some(event_id),
                steps: steps.clone(),
                entry,
                ..Default::default()
            });
        }
    }

    // A modal click may run one explicit dialogue sequence while map triggers stay paused.
    pub fn speak_to(&mut self, npc_id: i32) {
        self.dialogue = Some(EventSequence {
            steps: vec![EvtStep {
                step: 0,
                event: GameEvent::SpeakNPC { npc_id },
            }],
            ..Default::default()
        });
    }

    pub fn select_topic(&mut self, id: u16, global: &EvtFile) {
        self.dialogue = global.events.get(&id).map(|steps| EventSequence {
            event_id: Some(id),
            steps: steps.clone(),
            ..Default::default()
        });
    }

    pub(crate) fn take_dialogue(&mut self) -> Option<EventSequence> {
        self.dialogue.take()
    }

    /// Clear all pending sequences.
    pub fn clear(&mut self) {
        self.sequences.clear();
        self.waiting = None;
        self.resumed = None;
        self.dialogue = None;
    }

    /// Only standalone UI feedback can bypass a paused script. A sound in
    /// a map sequence may sit behind a conditional jump and never execute.
    pub(crate) fn pop_feedback(&mut self) -> Option<EventSequence> {
        let index = self.sequences.iter().position(|seq| {
            seq.event_id.is_none()
                && matches!(
                    seq.steps.as_slice(),
                    [EvtStep {
                        event: GameEvent::Hint { .. }
                            | GameEvent::StatusText { .. }
                            | GameEvent::PlaySound { .. }
                            | GameEvent::PlaySoundAt { .. }
                            | GameEvent::CharacterAnimation { .. }
                            | GameEvent::ShowFace { .. },
                        ..
                    }]
                )
        })?;
        self.sequences.remove(index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_feedback_does_not_consume_map_script_steps() {
        let mut queue = EventQueue::default();
        queue.sequences.push_back(EventSequence {
            event_id: Some(7),
            steps: vec![EvtStep {
                step: 4,
                event: GameEvent::PlaySound { sound_id: 1 },
            }],
            ..Default::default()
        });
        queue.push_single(GameEvent::SpeakNPC { npc_id: 5 });
        queue.push_single(GameEvent::Hint {
            str_id: 0,
            text: "Exit".into(),
        });
        queue.push_single(GameEvent::PlaySound { sound_id: 2 });
        assert!(matches!(
            queue.pop_feedback().unwrap().steps[0].event,
            GameEvent::Hint { .. }
        ));
        assert!(matches!(
            queue.pop_feedback().unwrap().steps[0].event,
            GameEvent::PlaySound { sound_id: 2 }
        ));
        assert!(queue.pop_feedback().is_none());
        let script = queue.pop().unwrap();
        assert_eq!(script.event_id, Some(7));
        assert_eq!(script.steps[0].step, 4);
        assert!(matches!(
            queue.pop().unwrap().steps[0].event,
            GameEvent::SpeakNPC { npc_id: 5 }
        ));
        assert!(queue.pop().is_none());
    }
}

#[test]
fn explicit_dialogue_choices_cannot_resume_or_leak_into_the_world() {
    let mut q = EventQueue::default();
    q.push_single(GameEvent::SpeakInHouse { house_id: 92 });
    q.speak_to(1);
    assert!(matches!(
        q.take_dialogue().unwrap().steps[0].event,
        GameEvent::SpeakNPC { npc_id: 1 }
    ));
    assert!(matches!(
        q.pop().unwrap().steps[0].event,
        GameEvent::SpeakInHouse { house_id: 92 }
    ));
    q.speak_to(2);
    q.clear();
    assert!(q.take_dialogue().is_none());
}

#[test]
#[ignore = "uses installed OUTE3.EVT"]
fn sword_in_stone_reload_can_jump_back_to_the_empty_pedestal() {
    let assets = crate::mm6::assets::GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut world = bevy::prelude::World::new();
    super::super::load_map_events(&mut world.commands(), &assets, "oute3");
    world.flush();
    let events = world.resource::<super::super::MapEvents>();
    let evt = events.evt.as_ref().unwrap();
    assert!(!evt.events.contains_key(&37));
    let steps = &evt.events[&226];
    let start = steps
        .iter()
        .position(|s| matches!(s.event, GameEvent::OnMapReload))
        .unwrap()
        + 1;
    let mut queue = EventQueue::default();
    queue.push_from(226, evt, start);
    let seq = queue.pop().unwrap();
    let mut pc = seq.entry;
    assert_eq!(seq.steps[pc].step, 10);
    pc += 1;
    assert!(super::control_flow::execute_conditional_jump(
        &seq.steps,
        &mut pc,
        7,
        "quest bit 302"
    ));
    assert!(matches!(
        &seq.steps[pc].event,
        GameEvent::SetSprite { decoration_id: 339, sprite_name, .. } if sprite_name == "swrdstx"
    ));
    assert!(matches!(seq.steps[pc + 1].event, GameEvent::Exit));
}
