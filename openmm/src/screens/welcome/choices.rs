use super::{GameConfig, Profile};
use bevy::prelude::*;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Default)]
pub(super) enum Tab {
    #[default]
    All,
    World,
    Controls,
    Developer,
}

#[derive(Component, Clone, Copy, PartialEq, Debug, Deserialize)]
pub(super) enum Action {
    Page(Tab),
    Classic,
    Modern,
    Custom,
    Console,
    Water,
    OpenWorld,
    Debug,
    Bounds,
    Look,
    Sensitivity,
    Invert,
    Crosshair,
    Run,
    Arrows,
    Save,
    Skip,
}

#[derive(Deserialize)]
pub(super) struct Row {
    #[serde(default)]
    pub tab: Tab,
    pub action: Action,
    pub rect: [u32; 4],
    #[serde(default)]
    pub key: String,
    pub label: String,
    #[serde(default)]
    pub detail: String,
}

#[derive(Resource)]
pub(super) struct Choices {
    pub draft: GameConfig,
    pub error: bool,
    pub focus: Option<Action>,
    pub tab: Tab,
    pub rows: Vec<Row>,
}

impl Choices {
    pub fn new(cfg: &GameConfig) -> Self {
        Self {
            draft: cfg.clone(),
            error: false,
            focus: None,
            tab: Tab::World,
            rows: ron::from_str(include_str!("../../../assets/advanced.ron")).expect("Advanced preferences layout"),
        }
    }
    pub fn visible(&self) -> impl Iterator<Item = &Row> {
        self.rows.iter().filter(|r| r.tab == Tab::All || r.tab == self.tab)
    }
    pub fn change(&mut self, action: Action, original: &GameConfig) {
        use Action::*;
        let cfg = &mut self.draft;
        match action {
            Page(tab) => {
                self.tab = tab;
                self.focus = None;
            }
            Classic | Modern | Custom => {
                let modern = action == Modern;
                if action == Custom {
                    cfg.profile = Profile::Custom;
                    cfg.mouse_look = original.mouse_look;
                    cfg.always_run = original.always_run;
                    cfg.crosshair = original.crosshair;
                    cfg.always_strafe = original.always_strafe;
                    cfg.mouse_sensitivity_x = original.mouse_sensitivity_x;
                    cfg.mouse_sensitivity_y = original.mouse_sensitivity_y;
                    cfg.reflective_water = original.reflective_water;
                } else {
                    cfg.profile = if modern { Profile::Modern } else { Profile::Classic };
                    cfg.mouse_look = modern;
                    cfg.always_run = modern;
                    cfg.crosshair = modern;
                    cfg.always_strafe = false;
                }
            }
            OpenWorld if cfg.profile == Profile::Modern => cfg.open_world = !cfg.open_world,
            Water if cfg.profile != Profile::Classic => cfg.reflective_water = !cfg.reflective_water,
            Debug => cfg.debug = !cfg.debug,
            Bounds => cfg.debug_play_area = !cfg.debug_play_area,
            Console => cfg.console = !cfg.console,
            Run => cfg.always_run = !cfg.always_run,
            Crosshair => cfg.crosshair = !cfg.crosshair,
            Look => cfg.mouse_look = !cfg.mouse_look,
            Arrows if cfg.mouse_look => cfg.always_strafe = !cfg.always_strafe,
            Invert => cfg.mouse_sensitivity_y = -cfg.mouse_sensitivity_y,
            Sensitivity => {
                let next = [0.5, 0.75, 1., 1.25, 1.5, 2.]
                    .into_iter()
                    .find(|&v| v > cfg.mouse_sensitivity_x.abs())
                    .unwrap_or(0.5);
                cfg.mouse_sensitivity_x = next.copysign(cfg.mouse_sensitivity_x);
                cfg.mouse_sensitivity_y = next.copysign(cfg.mouse_sensitivity_y);
            }
            _ => {}
        }
    }

    pub fn selected(&self, action: Action) -> bool {
        matches!(
            (action, self.draft.profile),
            (Action::Classic, Profile::Classic) | (Action::Modern, Profile::Modern) | (Action::Custom, Profile::Custom)
        )
    }

    pub fn status(&self, action: Action) -> String {
        use Action::*;
        let c = &self.draft;
        let on = match action {
            _ if self.selected(action) => return "Selected".into(),
            OpenWorld if c.profile != Profile::Modern => return "Modern only".into(),
            OpenWorld => c.open_world,
            Water if c.profile == Profile::Classic => return "Classic".into(),
            Water => c.reflective_water,
            Debug => c.debug,
            Bounds => c.debug_play_area,
            Console => c.console,
            Look => c.mouse_look,
            Run => c.always_run,
            Crosshair => c.crosshair,
            Invert => c.mouse_sensitivity_y.is_sign_negative(),
            Sensitivity => {
                return if c.mouse_sensitivity_x.abs() != c.mouse_sensitivity_y.abs() {
                    "Custom".into()
                } else {
                    format!("{:.0}%", 100. * c.mouse_sensitivity_x.abs())
                };
            }
            Arrows => {
                return if c.mouse_look && c.always_strafe {
                    "Strafe"
                } else {
                    "Turn"
                }
                .into();
            }
            _ => return String::new(),
        };
        if on { "On" } else { "Off" }.into()
    }
}

#[test]
fn open_world_requires_an_explicit_modern_choice() {
    let cfg = GameConfig::default();
    let mut choices = Choices::new(&cfg);
    assert!(choices.visible().any(|r| r.action == Action::OpenWorld && r.key == "O"));
    for action in [Action::Classic, Action::Custom] {
        choices.change(action, &cfg);
        choices.change(Action::OpenWorld, &cfg);
        assert!(!choices.draft.open_world);
    }
    choices.change(Action::Modern, &cfg);
    assert_eq!(choices.status(Action::OpenWorld), "Off");
    choices.change(Action::OpenWorld, &cfg);
    assert!(choices.draft.streaming());
    assert!(!cfg.streaming());
}
