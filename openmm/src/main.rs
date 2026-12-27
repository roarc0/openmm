use bevy::prelude::*;

use openmm::GamePlugin;

#[cfg(target_os = "linux")]
mod linux_audio;

fn main() -> AppExit {
    #[cfg(target_os = "linux")]
    if let Some(config) = linux_audio::desktop_config() {
        // SAFETY: single-threaded startup before Bevy creates any workers or audio devices.
        unsafe { std::env::set_var("ALSA_CONFIG_PATH", config) };
    }
    App::new().add_plugins(GamePlugin).run()
}
