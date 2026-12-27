//! Suspend a map script without consuming other events or replaying its prefix.
use super::{EventQueue, queue::EventSequence};
use crate::mm6::{
    game::ui::{UiMode, UiState, journal},
    screens::{fonts::GameFonts, runtime::ScreenLayers},
};
use bevy::{input::keyboard::KeyboardInput, prelude::*};
use openmm_data::{enums::EvtTargetCharacter, evt::GameEvent};

pub(super) struct Continuation {
    pub sequence: EventSequence,
    pub target: EvtTargetCharacter,
    pub message: String,
}

impl Continuation {
    pub(super) fn display(&self, ui: &mut UiState, fonts: &GameFonts) {
        let text = match &self.sequence.steps[self.sequence.entry - 1].event {
            GameEvent::InputString { strings, .. } => {
                ui.prompt_entry = Some(String::new());
                ui.question.clone_from(&strings[0]);
                &self.message
            }
            _ => {
                ui.prompt_entry = None;
                &self.message
            }
        };
        ui.prompt_page = 0;
        ui.prompt_lines.clear();
        journal::wrap(text, |s| fonts.measure(s, "arrus") <= 436, &mut ui.prompt_lines);
        ui.mode = UiMode::EventPrompt;
    }

    fn answer(&mut self, reply: &str) -> bool {
        let steps = &self.sequence.steps;
        let mut i = self.sequence.entry - 1;
        // OUTD3 210 tests the same input against consecutive answer pairs.
        while let Some(GameEvent::InputString { strings, jump_step, .. }) = steps.get(i).map(|s| &s.event) {
            if strings[1..]
                .iter()
                .any(|a| !a.is_empty() && reply.eq_ignore_ascii_case(a))
            {
                let Some(dest) = steps.iter().position(|s| s.step == *jump_step) else {
                    return false;
                };
                self.sequence.entry = dest;
                return true;
            }
            i += 1;
        }
        self.sequence.entry = i;
        true
    }
}

// MM6 0x43a91e anchors the leather and endcap independently at y=352 and 347.
pub(super) fn layout(ui: Res<UiState>, mut nodes: Query<(&crate::mm6::screens::runtime::RuntimeElement, &mut Node)>) {
    if ui.mode != UiMode::EventPrompt {
        return;
    }
    let lines = ui.prompt_lines.len().saturating_sub(ui.prompt_page * 6).min(6);
    let height = (lines * 16 + 7) as f32;
    for (element, mut node) in &mut nodes {
        if element.screen_id != "event_prompt" {
            continue;
        }
        let anchor = match element.element_id.as_str() {
            "background" => {
                node.height = Val::Percent(height * 100. / 480.);
                352.
            }
            "border" => 347.,
            _ => continue,
        };
        node.top = Val::Percent((anchor - height) * 100. / 480.);
        node.display = if lines == 0 { Display::None } else { Display::Flex };
    }
}

pub(super) fn input(
    pads: Query<&Gamepad>,
    console: Option<Res<crate::mm6::screens::debug::console::ConsoleState>>,
    mut keyboard: MessageReader<KeyboardInput>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut queue: ResMut<EventQueue>,
    mut ui: ResMut<UiState>,
    layers: Res<ScreenLayers>,
) {
    if ui.mode != UiMode::EventPrompt || layers.top_modal_id() != Some("event_prompt") {
        keyboard.clear();
        return;
    }
    let mut dismiss = mouse.just_pressed(MouseButton::Left) && ui.prompt_entry.is_none();
    let controller = !console.is_some_and(|c| c.open);
    dismiss |= controller && pads.iter().any(|pad| pad.just_pressed(GamepadButton::South));
    let mut cancel = controller && pads.iter().any(|pad| pad.just_pressed(GamepadButton::East));
    for key in keyboard.read().filter(|k| k.state.is_pressed()) {
        if key.repeat && key.key_code != KeyCode::Backspace {
            continue;
        }
        if key.key_code == KeyCode::Escape {
            cancel = true;
            break;
        }
        let Some(reply) = ui.prompt_entry.as_mut() else {
            dismiss = true;
            break;
        };
        match key.key_code {
            KeyCode::Enter | KeyCode::NumpadEnter => {
                dismiss = true;
                break;
            }
            KeyCode::Backspace => {
                reply.pop();
            }
            _ => {
                if let Some(chars) = &key.text {
                    for c in chars.chars().filter(|c| !c.is_control()) {
                        if reply.len() + c.len_utf8() <= 63 {
                            reply.push(c);
                        }
                    }
                }
            }
        }
    }
    keyboard.clear();
    if !cancel && !dismiss {
        return;
    }
    if !cancel && (ui.prompt_page + 1) * 6 < ui.prompt_lines.len() {
        ui.prompt_page += 1;
        return;
    }
    if let Some(mut pending) = queue.waiting.take()
        && (!cancel || ui.prompt_entry.is_none())
        && ui.prompt_entry.as_deref().is_none_or(|reply| pending.answer(reply))
    {
        queue.resumed = Some(pending);
    }
    ui.prompt_entry = None;
    ui.prompt_lines.clear();
    ui.mode = UiMode::World;
}

#[test]
#[ignore = "uses the installed MM6 event and string tables"]
fn campaign_question_targets_and_alternate_answers() {
    use openmm_data::EvtFile;
    let assets = openmm_data::Assets::new(openmm_data::get_data_path()).unwrap();
    let mut count = 0;
    for map in ["cd1", "cd2", "cd3", "d08", "outd3", "pyramid"] {
        let file = EvtFile::parse(&assets, map).unwrap();
        for (id, steps) in file.events {
            for (index, step) in steps.iter().enumerate() {
                let GameEvent::InputString { strings, jump_step, .. } = &step.event else {
                    continue;
                };
                count += 1;
                assert!(!strings[0].is_empty(), "{map} {id}");
                let mut pending = Continuation {
                    sequence: EventSequence {
                        origin: None,
                        decoration: None,
                        event_id: Some(id),
                        steps: steps.clone(),
                        entry: index + 1,
                    },
                    target: EvtTargetCharacter::Party,
                    message: String::new(),
                };
                for answer in &strings[1..] {
                    assert!(!answer.is_empty(), "{map} {id}");
                    pending.sequence.entry = index + 1;
                    assert!(pending.answer(&answer.to_ascii_uppercase()));
                    assert_eq!(steps[pending.sequence.entry].step, *jump_step, "{map} {id}");
                }
                pending.sequence.entry = index + 1;
                assert!(pending.answer(&format!("{} ", strings[1])));
                if map == "outd3" && step.step == 7 {
                    assert_eq!(steps[pending.sequence.entry].step, 9);
                    let GameEvent::InputString { strings, .. } = &steps[index + 1].event else {
                        panic!()
                    };
                    pending.sequence.entry = index + 1;
                    assert!(pending.answer(&strings[1]));
                    assert_eq!(steps[pending.sequence.entry].step, 14);
                } else {
                    assert_eq!(pending.sequence.entry, index + 1, "{map} {id}");
                }
            }
        }
    }
    assert_eq!(count, 19);
}

#[test]
fn modal_keyboard_resumes_exactly_once_and_cancellation_drops_the_script() {
    use bevy::input::{ButtonState, keyboard::Key};
    use openmm_data::evt::EvtStep;
    let mut app = App::new();
    let mut layers = ScreenLayers::default();
    let panel: crate::mm6::screens::Screen =
        ron::from_str(include_str!("../../../../../assets/mm6/screens/event_prompt.ron")).unwrap();
    layers.order.push(panel.id.clone());
    layers.screens.insert(panel.id.clone(), panel);
    app.insert_resource(layers)
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<UiState>()
        .init_resource::<EventQueue>()
        .add_message::<KeyboardInput>()
        .add_systems(PostUpdate, input);
    let send = |app: &mut App, key_code, text: Option<&str>| {
        app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::Enter,
            state: ButtonState::Pressed,
            text: text.map(Into::into),
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
    };
    for cancel in [false, true] {
        let steps = vec![
            EvtStep {
                step: 0,
                event: GameEvent::InputString {
                    question: 1,
                    answers: [2, 3],
                    jump_step: 8,
                    strings: Box::new(["?".into(), "ab".into(), "xy".into()]),
                },
            },
            EvtStep {
                step: 1,
                event: GameEvent::Exit,
            },
            EvtStep {
                step: 8,
                event: GameEvent::Exit,
            },
        ];
        app.world_mut().resource_mut::<EventQueue>().waiting = Some(Continuation {
            sequence: EventSequence {
                origin: None,
                decoration: None,
                event_id: Some(9),
                steps,
                entry: 1,
            },
            target: EvtTargetCharacter::Player2,
            message: String::new(),
        });
        let mut ui = app.world_mut().resource_mut::<UiState>();
        ui.mode = UiMode::EventPrompt;
        ui.prompt_entry = Some(String::new());
        send(&mut app, KeyCode::KeyX, Some("Xz"));
        send(&mut app, KeyCode::Backspace, None);
        send(&mut app, KeyCode::KeyY, Some("y"));
        app.update();
        assert_eq!(app.world().resource::<UiState>().prompt_entry.as_deref(), Some("Xy"));
        send(&mut app, if cancel { KeyCode::Escape } else { KeyCode::Enter }, None);
        app.update();
        assert_eq!(app.world().resource::<UiState>().mode, UiMode::World);
        let mut queue = app.world_mut().resource_mut::<EventQueue>();
        assert!(queue.waiting.is_none());
        if !cancel {
            let cont = queue.resumed.take().unwrap();
            assert_eq!(cont.sequence.entry, 2);
            assert_eq!(cont.target, EvtTargetCharacter::Player2);
        }
        assert!(queue.resumed.is_none());
    }
}
