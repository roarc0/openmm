pub mod config;
pub mod log;
#[cfg(feature = "shuffle")]
pub mod shuffle;

/// Resolve a game's RON directory in a source checkout or an installed bundle.
pub(crate) fn screens_dir(game: openmm_data::games::Game) -> std::path::PathBuf {
    edition_assets(game).join("screens")
}

pub(crate) fn edition_assets(game: openmm_data::games::Game) -> std::path::PathBuf {
    use std::path::PathBuf;
    let relative = PathBuf::from("assets").join(game.edition().folder);
    std::env::var_os("BEVY_ASSET_ROOT")
        .map(PathBuf::from)
        .into_iter()
        .chain([PathBuf::from("openmm"), PathBuf::new()])
        .chain(
            std::env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(PathBuf::from)),
        )
        .map(|base| base.join(&relative))
        .find(|path| path.is_dir())
        .unwrap_or(relative)
}
