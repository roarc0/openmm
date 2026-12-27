use bevy::prelude::*;

/// Map a key name string to a Bevy KeyCode.
pub fn parse_key_code(name: &str) -> Option<KeyCode> {
    let n = name.trim();
    if n.is_empty() {
        return None;
    }
    let upper = n.to_ascii_uppercase();

    Some(match upper.as_str() {
        "ESC" | "ESCAPE" => KeyCode::Escape,
        "RETURN" | "ENTER" => KeyCode::Enter,
        "SPACE" => KeyCode::Space,
        "TAB" => KeyCode::Tab,
        "BACKSPACE" => KeyCode::Backspace,
        "DEL" | "DELETE" => KeyCode::Delete,
        "UP" => KeyCode::ArrowUp,
        "DOWN" => KeyCode::ArrowDown,
        "LEFT" => KeyCode::ArrowLeft,
        "RIGHT" => KeyCode::ArrowRight,
        // Letters
        "A" => KeyCode::KeyA,
        "B" => KeyCode::KeyB,
        "C" => KeyCode::KeyC,
        "D" => KeyCode::KeyD,
        "E" => KeyCode::KeyE,
        "F" => KeyCode::KeyF,
        "G" => KeyCode::KeyG,
        "H" => KeyCode::KeyH,
        "I" => KeyCode::KeyI,
        "J" => KeyCode::KeyJ,
        "K" => KeyCode::KeyK,
        "L" => KeyCode::KeyL,
        "M" => KeyCode::KeyM,
        "N" => KeyCode::KeyN,
        "O" => KeyCode::KeyO,
        "P" => KeyCode::KeyP,
        "Q" => KeyCode::KeyQ,
        "R" => KeyCode::KeyR,
        "S" => KeyCode::KeyS,
        "T" => KeyCode::KeyT,
        "U" => KeyCode::KeyU,
        "V" => KeyCode::KeyV,
        "W" => KeyCode::KeyW,
        "X" => KeyCode::KeyX,
        "Y" => KeyCode::KeyY,
        "Z" => KeyCode::KeyZ,
        // Numbers
        "0" => KeyCode::Digit0,
        "1" => KeyCode::Digit1,
        "2" => KeyCode::Digit2,
        "3" => KeyCode::Digit3,
        "4" => KeyCode::Digit4,
        "5" => KeyCode::Digit5,
        "6" => KeyCode::Digit6,
        "7" => KeyCode::Digit7,
        "8" => KeyCode::Digit8,
        "9" => KeyCode::Digit9,
        // Function keys
        "F1" => KeyCode::F1,
        "F2" => KeyCode::F2,
        "F3" => KeyCode::F3,
        "F4" => KeyCode::F4,
        "F5" => KeyCode::F5,
        "F6" => KeyCode::F6,
        "F7" => KeyCode::F7,
        "F8" => KeyCode::F8,
        "F9" => KeyCode::F9,
        "F10" => KeyCode::F10,
        "F11" => KeyCode::F11,
        "F12" => KeyCode::F12,
        _other => {
            warn!("unknown key name: '{}'", n);
            return None;
        }
    })
}

/// Map a Bevy KeyCode back to a canonical key name string.
pub fn get_key_name(code: KeyCode) -> Option<&'static str> {
    Some(match code {
        KeyCode::Escape => "Escape",
        KeyCode::Enter => "Enter",
        KeyCode::Space => "Space",
        KeyCode::Tab => "Tab",
        KeyCode::Backspace => "Backspace",
        KeyCode::Delete => "Delete",
        KeyCode::ArrowUp => "Up",
        KeyCode::ArrowDown => "Down",
        KeyCode::ArrowLeft => "Left",
        KeyCode::ArrowRight => "Right",
        // Letters
        KeyCode::KeyA => "A",
        KeyCode::KeyB => "B",
        KeyCode::KeyC => "C",
        KeyCode::KeyD => "D",
        KeyCode::KeyE => "E",
        KeyCode::KeyF => "F",
        KeyCode::KeyG => "G",
        KeyCode::KeyH => "H",
        KeyCode::KeyI => "I",
        KeyCode::KeyJ => "J",
        KeyCode::KeyK => "K",
        KeyCode::KeyL => "L",
        KeyCode::KeyM => "M",
        KeyCode::KeyN => "N",
        KeyCode::KeyO => "O",
        KeyCode::KeyP => "P",
        KeyCode::KeyQ => "Q",
        KeyCode::KeyR => "R",
        KeyCode::KeyS => "S",
        KeyCode::KeyT => "T",
        KeyCode::KeyU => "U",
        KeyCode::KeyV => "V",
        KeyCode::KeyW => "W",
        KeyCode::KeyX => "X",
        KeyCode::KeyY => "Y",
        KeyCode::KeyZ => "Z",
        // Numbers
        KeyCode::Digit0 => "0",
        KeyCode::Digit1 => "1",
        KeyCode::Digit2 => "2",
        KeyCode::Digit3 => "3",
        KeyCode::Digit4 => "4",
        KeyCode::Digit5 => "5",
        KeyCode::Digit6 => "6",
        KeyCode::Digit7 => "7",
        KeyCode::Digit8 => "8",
        KeyCode::Digit9 => "9",
        // Function keys
        KeyCode::F1 => "F1",
        KeyCode::F2 => "F2",
        KeyCode::F3 => "F3",
        KeyCode::F4 => "F4",
        KeyCode::F5 => "F5",
        KeyCode::F6 => "F6",
        KeyCode::F7 => "F7",
        KeyCode::F8 => "F8",
        KeyCode::F9 => "F9",
        KeyCode::F10 => "F10",
        KeyCode::F11 => "F11",
        KeyCode::F12 => "F12",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_key_code_accepts_escape_aliases() {
        assert_eq!(parse_key_code("Escape"), Some(KeyCode::Escape));
        assert_eq!(parse_key_code("Esc"), Some(KeyCode::Escape));
        assert_eq!(parse_key_code("esc"), Some(KeyCode::Escape));
    }

    #[test]
    fn parse_key_code_is_case_insensitive() {
        assert_eq!(parse_key_code("return"), Some(KeyCode::Enter));
        assert_eq!(parse_key_code("f11"), Some(KeyCode::F11));
        assert_eq!(parse_key_code("n"), Some(KeyCode::KeyN));
    }
}

/// Live settings which have no equivalent in openmm.toml yet.
#[derive(Resource)]
pub(crate) struct ControlSettings {
    pub walk_sound: bool,
    pub show_damage: bool,
    pub turning: Turning,
    pub voice_volume: f32,
}
impl Default for ControlSettings {
    fn default() -> Self {
        Self {
            walk_sound: true,
            show_damage: true,
            turning: Turning::Profile,
            voice_volume: 1.,
        }
    }
}

#[derive(Clone, Copy)]
pub(crate) enum Turning {
    Profile,
    Sixteen,
    ThirtyTwo,
    Smooth,
}

impl Turning {
    pub fn steps(self, cfg: &crate::system::config::GameConfig) -> Option<u8> {
        match self {
            Self::Profile => (cfg.profile == crate::system::config::Profile::Classic).then_some(16),
            Self::Sixteen => Some(16),
            Self::ThirtyTwo => Some(32),
            Self::Smooth => None,
        }
    }

    /// MM6.exe 0x44f2fc..0x44f307 divides and multiplies by TurnDelta on load.
    pub fn loaded_yaw(self, cfg: &crate::system::config::GameConfig, yaw: f32) -> f32 {
        use crate::mm6::game::map::coords::{bevy_to_mm6_direction, mm6_to_bevy_yaw};
        let Some(steps) = self.steps(cfg) else { return yaw };
        let step = 2048 / i32::from(steps);
        mm6_to_bevy_yaw(bevy_to_mm6_direction(yaw) / step * step)
    }
}

#[test]
fn loaded_heading_matches_goblinwatch_readback() {
    use crate::mm6::{
        game::map::coords::{bevy_to_mm6_direction, mm6_to_bevy_yaw},
        system::config::{GameConfig, Profile},
    };
    let mut cfg = GameConfig::default();
    let raw = mm6_to_bevy_yaw(1400);
    assert_eq!(Turning::Profile.loaded_yaw(&cfg, raw), raw);
    cfg.apply_profile(Profile::Classic);
    for (mode, expected) in [
        (Turning::Profile, 1280),
        (Turning::Sixteen, 1280),
        (Turning::ThirtyTwo, 1344),
        (Turning::Smooth, 1400),
    ] {
        assert_eq!(bevy_to_mm6_direction(mode.loaded_yaw(&cfg, raw)), expected);
    }
}
