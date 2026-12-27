use super::*;
use crate::mm6::{
    game::ui::UiState,
    screens::{
        REF_H, REF_W,
        runtime::{RuntimeElement, ScreenActions, ScreenLayers},
    },
};
use bevy::window::PrimaryWindow;
use openmm_data::{assets::global_text::Label, save::character::SaveCharacter};
pub(super) struct Labels(std::collections::HashMap<String, String>);
impl PropertySource for Labels {
    fn source_name(&self) -> &str {
        "travel"
    }
    fn resolve(&self, path: &str) -> Option<String> {
        self.0.get(path).cloned()
    }
}
impl Labels {
    pub(super) fn new(a: &GameAssets, c: &SaveCharacter, now_ticks: u64, count: usize) -> Self {
        let data = a.data();
        let mut labels = std::collections::HashMap::new();
        for (key, label) in [
            ("title", Label::Lloyd),
            ("place", Label::SetBeacon),
            ("go", Label::RecallBeacon),
        ] {
            labels.insert(key.into(), data.text.get(label).unwrap_or_default().into());
        }
        for i in 0..count.min(5) {
            let (name, remaining) = if let Some((d, left)) = c.recall_at_tick(a.assets(), i, now_ticks) {
                (
                    data.mapstats.get(&d.map).map(|m| m.name.clone()).unwrap_or(d.map),
                    format!("{}d {}h {}m", left / 1440, left / 60 % 24, left % 60),
                )
            } else {
                (
                    data.text.get(Label::EmptyBeacon).unwrap_or_default().to_owned(),
                    String::new(),
                )
            };
            labels.insert(format!("name{i}"), name);
            labels.insert(format!("time{i}"), remaining);
        }
        Self(labels)
    }
}

pub(crate) fn select(
    focus: Res<crate::mm6::screens::gamepad::Focus>,
    layers: Res<ScreenLayers>,
    mut p: ResMut<Picker>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut actions: MessageWriter<ScreenActions>,
    mut cast: MessageWriter<casting::Command>,
    mut nodes: Query<(&RuntimeElement, &mut Visibility)>,
    mut ui: ResMut<UiState>,
    assets: Res<GameAssets>,
    save: Res<ActiveSave>,
    clock: Res<GameTime>,
) {
    let Some(panel) = [TOWN, SET, RECALL]
        .into_iter()
        .find(|id| layers.top_modal_id() == Some(id))
    else {
        return;
    };
    let Some(screen) = layers.input_screen(panel) else {
        return;
    };
    let pos = windows.single().ok().and_then(|w| {
        w.cursor_position()
            .map(|pos| pos * Vec2::new(REF_W / w.width(), REF_H / w.height()))
    });
    let pointer = pos.and_then(|pt| {
        screen
            .elements
            .iter()
            .filter_map(|e| e.as_image())
            .find(|e| {
                let start = Vec2::from(e.position);
                (e.id.starts_with("slot") || e.id == "switch")
                    && Rect::from_corners(start, start + Vec2::from(e.size)).contains(pt)
            })
            .map(|e| e.id.as_str())
    });
    let focused = focus
        .target
        .and_then(|id| nodes.get(id).ok())
        .map(|(elem, _)| elem.element_id.clone());
    let hover = focused.as_deref().or(pointer);
    for (e, mut v) in &mut nodes {
        if e.screen_id == panel
            && panel != TOWN
            && let Some(n) = e.element_id.strip_prefix("slot").and_then(|s| s.parse::<usize>().ok())
        {
            v.set_if_neq(if n < p.count {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
    let pressed = mouse.just_pressed(MouseButton::Left) || focus.select;
    if keys.just_pressed(KeyCode::Escape) {
        ui.footer.clear();
        return;
    }
    if panel != TOWN && (hover == Some("switch") && pressed || keys.just_pressed(KeyCode::Tab)) {
        let next = if panel == SET { RECALL } else { SET };
        actions.write(ScreenActions {
            actions: vec![format!(r#"HideScreen("{panel}")"#), format!(r#"ShowScreen("{next}")"#)],
        });
        return;
    }
    let key = [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
    ]
    .iter()
    .position(|k| keys.just_pressed(*k));
    let Some(i) = key
        .or_else(|| hover?.strip_prefix("slot")?.parse().ok())
        .filter(|&i| i < p.count)
    else {
        ui.footer.clear();
        return;
    };
    let data = assets.data();
    let dest = match panel {
        TOWN => data.portals.0.get(i).map(|(_, d)| d.clone()),
        RECALL => save.party.characters[p.caster]
            .recall_at_tick(assets.assets(), i, clock.ticks())
            .map(|(d, _)| d),
        _ => None,
    };
    if let Some(d) = dest {
        let name = data.mapstats.get(&d.map).map(|m| m.name.as_str()).unwrap_or(&d.map);
        ui.footer.set(
            &data
                .text
                .get(if panel == TOWN {
                    Label::PortalTo
                } else {
                    Label::RecallTo
                })
                .unwrap_or_default()
                .replace("%s", name),
        );
    } else if panel != SET {
        ui.footer.clear();
        return;
    }
    if pressed || key.is_some() {
        ui.footer.clear();
        p.choice = Some((panel, i));
        cast.write(if let Some(item) = p.scroll {
            casting::Command::Scroll {
                owner: p.caster,
                item,
                target: p.caster,
            }
        } else {
            casting::Command::Begin {
                caster: p.caster,
                id: p.spell,
            }
        });
    }
}
