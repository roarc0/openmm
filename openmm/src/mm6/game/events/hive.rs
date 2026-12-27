//! MM6.exe 0x4031B3 runs these effects on monster death, outside HIVE.EVT.
use super::{EventQueue, event_handlers::apply_teleport, rest};
use crate::mm6::game::{
    map::indoor::{BlvDoors, trigger_door},
    optional::OptionalWrite,
    player::{Player, party::Party},
    save::ActiveSave,
    sound::effects::PlayUiSoundEvent,
    state::{GameTime, WorldState},
    ui::{Ending, UiMode, UiState, set_ui_mode},
};
use bevy::{
    ecs::system::SystemParam,
    prelude::*,
    window::{CursorOptions, PrimaryWindow},
};
use openmm_data::assets::provider::monster::hive::{DOORS, EXIT_DIRECTION, EXIT_POSITION, REINFORCEMENTS};

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Boss {
    Queen,
    Reactor,
}

impl Boss {
    // DDM/DLV decoding has already converted the one-based monster ID.
    pub(crate) fn from_index(index: u8) -> Option<Self> {
        match index {
            171 => Some(Self::Queen),
            172 => Some(Self::Reactor),
            _ => None,
        }
    }
    pub(crate) fn bit(self) -> i32 {
        match self {
            Self::Queen => 202,
            Self::Reactor => 180,
        }
    }
}

#[derive(SystemParam)]
pub(crate) struct Scene<'w, 's> {
    player: Query<'w, 's, &'static mut Transform, With<Player>>,
    doors: Option<ResMut<'w, BlvDoors>>,
    queue: ResMut<'w, EventQueue>,
    ui: ResMut<'w, UiState>,
    cursor: Query<'w, 's, &'static mut CursorOptions, With<PrimaryWindow>>,
    sounds: Option<MessageWriter<'w, PlayUiSoundEvent>>,
}

pub(crate) fn on_death(
    In(boss): In<Boss>,
    mut world: ResMut<WorldState>,
    mut save: ResMut<ActiveSave>,
    mut party: ResMut<Party>,
    clock: Res<GameTime>,
    mut scene: Scene,
    assets: Option<Res<crate::mm6::assets::GameAssets>>,
) {
    if world.game_vars.has_qbit(boss.bit()) {
        return;
    }
    if boss == Boss::Queen {
        world.game_vars.set_qbit(boss.bit());
        scene.sounds.try_write(PlayUiSoundEvent { sound_id: 997 });
        return;
    }
    // The ritual is consumed by exit event 60, never by the reactor itself.
    if !save.party.characters.iter().any(|c| c.item_ids().any(|id| id == 544)) {
        scene.queue.clear();
        set_ui_mode(&mut scene.ui, &mut scene.cursor, UiMode::Ending(Ending::start(false)));
        return;
    }
    world.game_vars.set_qbit(boss.bit());
    let map = world.map.name.to_string();
    world.game_vars.summons.entry(map).or_default().extend(REINFORCEMENTS);
    if let Some(doors) = scene.doors.as_deref_mut() {
        for (id, action) in DOORS {
            trigger_door(doors, id, action);
        }
    }
    if let Ok(mut tf) = scene.player.single_mut() {
        apply_teleport(&mut tf, EXIT_POSITION, EXIT_DIRECTION, 0.);
    }
    scene.sounds.try_write(PlayUiSoundEvent { sound_id: 232 });
    for (m, c) in party.members.iter_mut().zip(&mut save.party.characters) {
        c.clear_conditions();
        m.conditions = 0;
    }
    rest::restore(
        &mut party,
        &mut save,
        clock.total_minutes(),
        assets.as_ref().and_then(|a| a.data().growth.as_ref()),
    );
}
