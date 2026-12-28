//! Outdoor time cues come from the current decoration, including EVT replacements.
use bevy::prelude::*;

use super::effects::{PlayOnceSoundEvent, SoundSource};
use crate::mm6::{
    GameState,
    game::{events::scripting::decorations::Hidden, map::is_outdoor, state::GameTime, ui::is_world_mode},
};

/// Only decorations with a dawn or dusk flag need an emitter.
#[derive(Component)]
pub(crate) struct DecorationCue {
    pub id: u16,
    pub dawn: bool,
    pub dusk: bool,
    pub position: Vec3,
}

#[derive(Resource, Default)]
struct DawnDuskState(Option<bool>);

pub struct DecorationSoundsPlugin;

impl Plugin for DecorationSoundsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DawnDuskState>()
            .add_systems(OnEnter(GameState::Game), |mut state: ResMut<DawnDuskState>| {
                state.0 = None
            })
            .add_systems(
                PostUpdate,
                dawn_dusk_sound_system
                    .after(crate::mm6::game::events::scripting::decorations::apply)
                    .run_if(in_state(GameState::Game))
                    .run_if(is_world_mode)
                    .run_if(is_outdoor),
            );
    }
}

fn dawn_dusk_sound_system(
    game_time: Res<GameTime>,
    mut state: ResMut<DawnDuskState>,
    emitters: Query<(Entity, &DecorationCue), Without<Hidden>>,
    mut sound_events: MessageWriter<PlayOnceSoundEvent>,
) {
    let is_day = (6..18).contains(&game_time.hour());
    // Entering an outdoor map at midday is not a sunrise.
    let Some(was_day) = state.0.replace(is_day) else { return };
    if is_day == was_day {
        return;
    }
    for (entity, cue) in &emitters {
        let play = if is_day { cue.dawn } else { cue.dusk };
        if play {
            sound_events.write(PlayOnceSoundEvent {
                source: SoundSource::Decoration(entity),
                sound_id: u32::from(cue.id),
                position: cue.position,
            });
        }
    }
}

#[test]
fn time_cues_follow_visible_replacements_once_per_transition() {
    let mut app = App::new();
    app.insert_resource(GameTime::from_calendar(1165, 0, 0, 12, 0))
        .init_resource::<DawnDuskState>()
        .add_message::<PlayOnceSoundEvent>()
        .add_systems(Update, dawn_dusk_sound_system);
    let cue = |id| DecorationCue {
        id,
        dawn: true,
        dusk: true,
        position: Vec3::X,
    };
    let old = app.world_mut().spawn(cue(10)).id();
    app.world_mut().spawn((cue(20), Hidden));
    let tick = |app: &mut App, hours| {
        app.world_mut().resource_mut::<GameTime>().advance_hours(hours);
        app.update();
        app.world_mut()
            .resource_mut::<Messages<PlayOnceSoundEvent>>()
            .drain()
            .map(|s| s.sound_id)
            .collect::<Vec<_>>()
    };
    assert!(tick(&mut app, 0.).is_empty());
    assert_eq!(tick(&mut app, 6.), [10]);
    assert!(tick(&mut app, 1.).is_empty());
    app.world_mut().despawn(old);
    app.world_mut().spawn(DecorationCue { dusk: false, ..cue(30) });
    assert_eq!(tick(&mut app, 11.), [30]);
    assert!(tick(&mut app, 12.).is_empty());
}
