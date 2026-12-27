/// Drive the post-Hive campaign through the shipped movie screens. No
/// synthetic CloseWindow actions or stage assignments. Each stream has to
/// reach its duration before the RON on_end action can progress the route.
pub(crate) fn play_victory_movies(app: &mut bevy::prelude::App) {
    use super::{
        PropertyRegistry,
        interaction::process_pending_actions,
        runtime::{InlineVideo, ScreenActions, ScreenLayers},
        spellbook,
        ui_assets::UiAssets,
        video::video_tick,
    };
    use crate::mm6::{
        GameState,
        game::{
            events::{houses::HouseAction, rest, skills},
            player::party::turns,
            save::slots::SaveManager,
            ui::{
                Ending, UiMode, UiState, journal::Journal, npc_dialogue::hire, overlay::OverlayPlugin,
                party_creation::CreationAction,
            },
        },
    };
    use bevy::prelude::*;
    use std::time::Duration;

    app.add_plugins(bevy::state::app::StatesPlugin)
        .init_state::<GameState>()
        .init_resource::<PropertyRegistry>()
        .init_resource::<UiAssets>()
        .init_resource::<Assets<AudioSource>>()
        .init_resource::<Time<Real>>()
        .init_resource::<SaveManager>()
        .init_resource::<Journal>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_message::<ScreenActions>()
        .add_message::<rest::Command>()
        .add_message::<skills::Command>()
        .add_message::<turns::Command>()
        .add_message::<spellbook::Command>()
        .add_message::<hire::Command>()
        .add_message::<HouseAction>()
        .add_message::<CreationAction>()
        .add_plugins(OverlayPlugin)
        .add_systems(PostUpdate, (process_pending_actions, video_tick).chain());
    let world = app.world_mut();
    world.resource_mut::<NextState<GameState>>().set(GameState::Game);
    world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
    world.resource_mut::<Time>().advance_by(Duration::ZERO);

    // MM6.exe 0x4A6D54..0x4A6DB5, ending id 600.
    for (stage, frames) in [
        (Ending::start(true), 176),
        (Ending::Dome, 109),
        (Ending::FinalSequence, 866),
    ] {
        app.update();
        let w = app.world_mut();
        assert_eq!(w.resource::<UiState>().mode, UiMode::Ending(stage));
        assert_eq!(w.resource::<ScreenLayers>().top_modal_id(), Some(stage.screen()));
        let mut videos = w.query::<&InlineVideo>();
        let video = videos.single(w).unwrap();
        assert_eq!(video.decoder.frame_count, frames);
        let duration = frames as f32 * video.spf;
        // Playback creates the first frame immediately. Stop just before
        // the final frame expires to catch early EOF or accidental skips.
        let tail = video.spf * 0.5;
        w.resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(duration - tail));
        app.update();
        let w = app.world_mut();
        assert_eq!(videos.single(w).unwrap().frames_shown, frames, "{stage:?} ended early");
        w.resource_mut::<Time>().advance_by(Duration::from_secs_f32(2. * tail));
        app.update();
        let w = app.world_mut();
        assert!(videos.iter(w).next().is_none(), "{stage:?} failed to finish");
        w.resource_mut::<Time>().advance_by(Duration::ZERO);
        app.update(); // Consume the production decoder's on_end action.
    }
    app.update();
    assert_eq!(app.world().resource::<UiState>().mode, UiMode::Ending(Ending::Victory));
    assert_eq!(
        app.world().resource::<ScreenLayers>().top_modal_id(),
        Some(Ending::Victory.screen())
    );
}
