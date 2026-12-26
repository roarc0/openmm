//! Some Linux installs ship PipeWire's ALSA defaults without enabling them.
//! In that case ALSA can take exclusive ownership of the HDMI device.
use std::{env, os::unix::fs::FileTypeExt, path::Path};

const ALSA: &str = "/usr/share/alsa/alsa.conf";
const PIPEWIRE: &str = "/usr/share/alsa/alsa.conf.d/99-pipewire-default.conf";

pub fn desktop_config() -> Option<String> {
    if env::var_os("ALSA_CONFIG_PATH").is_some() || env::var_os("ALSA_CARD").is_some() {
        return None;
    }
    let runtime = env::var_os("XDG_RUNTIME_DIR")?;
    let socket = Path::new(&runtime).join("pipewire-0");
    if !socket.metadata().ok()?.file_type().is_socket() {
        return None;
    }
    let home = env::home_dir()?;
    let config = env::var_os("XDG_CONFIG_HOME").map_or_else(|| home.join(".config"), Into::into);
    if home.join(".asoundrc").exists()
        || config.join("alsa/asoundrc").exists()
        || [
            "/etc/asound.conf",
            "/usr/etc/asound.conf",
            "/etc/alsa/conf.d",
            "/usr/etc/alsa/conf.d",
            "/var/lib/alsa/conf.d",
        ]
        .iter()
        .any(|p| Path::new(p).exists())
    {
        return None;
    }
    let plugin = [
        "/usr/lib64",
        "/usr/lib",
        "/usr/lib/x86_64-linux-gnu",
        "/usr/lib/aarch64-linux-gnu",
    ]
    .iter()
    .any(|dir| {
        Path::new(dir)
            .join("alsa-lib/libasound_module_pcm_pipewire.so")
            .is_file()
    });
    (plugin && Path::new(ALSA).is_file() && Path::new(PIPEWIRE).is_file()).then(|| format!("{ALSA}:{PIPEWIRE}"))
}
