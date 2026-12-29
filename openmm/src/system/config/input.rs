//! Gameplay bindings can be customized separately from the world preset and menu navigation.
use super::Profile;
use bevy_input::{gamepad::GamepadButton as Pad, keyboard::KeyCode as Key};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum StickAxis {
    LeftX,
    LeftY,
    RightX,
    RightY,
    Off,
}

pub const STOCK_AXES: [StickAxis; 4] = [StickAxis::LeftX, StickAxis::LeftY, StickAxis::RightX, StickAxis::RightY];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Binding {
    pub keys: Vec<Key>,
    pub buttons: Vec<Pad>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct InputConfig {
    pub profile: Profile,
    modern_base: bool,
    pub axes: [StickAxis; 4],
    overrides: BTreeMap<Action, Binding>,
    #[serde(skip)]
    pub mac: bool,
}

impl Default for InputConfig {
    fn default() -> Self {
        Self {
            profile: Profile::Classic,
            modern_base: false,
            axes: STOCK_AXES,
            overrides: BTreeMap::new(),
            mac: cfg!(target_os = "macos"),
        }
    }
}

macro_rules! actions {
    ($($id:ident, $label:literal, [$($key:ident),*], [$($pad:ident),*] $(, $hud:literal)?;)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
        pub enum Action { $($id),* }
        impl Action {
            pub const ALL: &[Self] = &[$(Self::$id),*];
            pub fn label(self) -> &'static str { match self { $(Self::$id => $label),* } }
            fn classic(self) -> &'static [Key] { match self { $(Self::$id => &[$(Key::$key),*]),* } }
            fn buttons(self) -> &'static [Pad] { match self { $(Self::$id => &[$(Pad::$pad),*]),* } }
            // Stable names used by the playing and turnbattle screen definitions.
            pub fn hud(name: &str) -> Option<Self> {
                match name { $($($hud => Some(Self::$id),)?)* _ => None }
            }
        }
    };
}

actions! {
    Forward, "Move forward", [ArrowUp], [];
    Backward, "Move backward", [ArrowDown], [];
    StrafeLeft, "Strafe left", [], [];
    StrafeRight, "Strafe right", [], [];
    TurnLeft, "Turn left", [ArrowLeft], [];
    TurnRight, "Turn right", [ArrowRight], [];
    Attack, "Attack", [KeyA], [RightTrigger,RightTrigger2], "A";
    Cast, "Cast ready spell", [KeyS], [LeftTrigger,LeftTrigger2], "S";
    Search, "Search / interact", [Space], [West];
    Interact, "Interact only", [KeyE], [East];
    Jump, "Jump", [KeyX], [South];
    Run, "Hold to run / walk", [ShiftLeft,ShiftRight], [];
    ToggleRun, "Toggle run", [CapsLock], [];
    Modifier, "Strafe / swap modifier", [ControlLeft,ControlRight], [];
    MouseLook, "Toggle mouse look", [F3], [];
    Inspect, "Hold to inspect", [], [RightThumb];
    Options, "Release cursor / options", [Escape], [LeftThumb];
    TurnBattle, "Toggle turn-based combat", [Enter], [Start], "Return";
    Pass, "Pass turn", [KeyB], [South], "B";
    Next, "Next character", [Tab], [North], "Tab";
    Member1, "Character 1", [Digit1], [DPadLeft], "1";
    Member2, "Character 2", [Digit2], [DPadUp], "2";
    Member3, "Character 3", [Digit3], [DPadDown], "3";
    Member4, "Character 4", [Digit4], [DPadRight], "4";
    Follower1, "Follower 1", [Digit5], [], "5";
    Follower2, "Follower 2", [Digit6], [], "6";
    Inventory, "Inventory", [KeyI], [], "I";
    Spellbook, "Spellbook", [KeyC], [], "C";
    Quests, "Quest log", [KeyQ], [], "Q";
    Notes, "Autonotes", [KeyN], [], "N";
    Calendar, "Calendar", [KeyT], [], "T";
    Map, "Map", [KeyM], [], "M";
    ZoomIn, "Zoom in", [Equal,NumpadAdd], [];
    ZoomOut, "Zoom out", [Minus,NumpadSubtract], [];
    Reference, "Quick reference", [KeyZ], [], "Z";
    Rest, "Rest", [KeyR], [], "R";
    Yell, "Yell", [KeyY], [], "Y";
    FlyUp, "Fly up", [PageUp], [RightTrigger2];
    FlyDown, "Fly down", [Insert], [LeftTrigger2];
    Land, "Land", [Home], [];
    ToggleFly, "Toggle flight", [], [Select];
    LookUp, "Look up", [PageDown], [];
    LookDown, "Look down", [Delete], [];
    Center, "Center view", [End], [];
}

impl InputConfig {
    pub fn select(&mut self, profile: Profile) {
        if profile == Profile::Custom
            && self.profile != Profile::Custom
            && self.overrides.is_empty()
            && self.axes == STOCK_AXES
        {
            self.modern_base = self.profile == Profile::Modern;
        }
        self.profile = profile;
    }

    pub fn sticks(&self, left: bevy::math::Vec2, right: bevy::math::Vec2) -> [f32; 4] {
        let axes = if self.profile == Profile::Custom {
            self.axes
        } else {
            STOCK_AXES
        };
        axes.map(|axis| match axis {
            StickAxis::LeftX => left.x,
            StickAxis::LeftY => left.y,
            StickAxis::RightX => right.x,
            StickAxis::RightY => right.y,
            StickAxis::Off => 0.,
        })
    }

    pub fn modern(&self) -> bool {
        self.profile == Profile::Modern || (self.profile == Profile::Custom && self.modern_base)
    }

    pub fn keys(&self, action: Action) -> &[Key] {
        use Action::*;
        use Key::*;
        if self.profile == Profile::Custom
            && let Some(binding) = self.overrides.get(&action)
        {
            return &binding.keys;
        }
        match action {
            Forward if self.modern() => &[KeyW],
            Backward if self.modern() => &[KeyS],
            StrafeLeft if self.modern() => &[KeyA],
            StrafeRight if self.modern() => &[KeyD],
            Attack if self.modern() => &[KeyQ],
            Cast if self.modern() => &[KeyE],
            Quests if self.modern() => &[KeyJ],
            Interact if self.modern() => &[KeyF],
            FlyUp if self.mac => &[PageUp, Quote],
            FlyDown if self.mac => &[Insert, Slash],
            Land if self.mac => &[Home, Semicolon],
            LookUp if self.mac => &[PageDown, Period],
            LookDown if self.mac => &[Delete, Comma],
            Center if self.mac => &[End, Backquote],
            _ => action.classic(),
        }
    }

    pub fn buttons(&self, action: Action) -> &[Pad] {
        if self.profile == Profile::Custom
            && let Some(binding) = self.overrides.get(&action)
        {
            return &binding.buttons;
        }
        action.buttons()
    }

    /// Transfer a control from any previous owner. Preserve the other device.
    pub fn bind(&mut self, target: Action, key: Option<Key>, button: Option<Pad>) {
        self.select(Profile::Custom);
        for &action in Action::ALL {
            let keys = self.keys(action);
            let buttons = self.buttons(action);
            if action != target
                && !key.is_some_and(|k| keys.contains(&k))
                && !button.is_some_and(|p| buttons.contains(&p))
            {
                continue;
            }
            let mut binding = Binding {
                keys: keys.to_vec(),
                buttons: buttons.to_vec(),
            };
            if let Some(k) = key {
                if action == target {
                    binding.keys = vec![k];
                } else {
                    binding.keys.retain(|v| *v != k);
                }
            } else if let Some(p) = button {
                if action == target {
                    binding.buttons = vec![p];
                } else {
                    binding.buttons.retain(|v| *v != p);
                }
            } else {
                binding = Binding::default();
            }
            self.overrides.insert(action, binding);
        }
    }
}
