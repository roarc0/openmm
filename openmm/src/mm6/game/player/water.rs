//! MM6 open-water contact, spell upkeep and drowning.
use super::{Player, PlayerPhysics, PlayerSettings, party::Party};
use crate::mm6::game::{
    actors::damage::wound,
    events::reactions::Reaction,
    map::collision::{BuildingColliders, MAX_STEP_UP, WaterMap},
    save::ActiveSave,
    state::{GameTime, WorldState},
};
use bevy::prelude::*;
use openmm_data::{save::buffs::PartyBuff, utils::time::TICKS_PER_MINUTE};

/// Whether the player can walk on water (e.g. from a spell).
#[derive(Resource, Default, PartialEq, Eq, Debug)]
pub(crate) enum WaterWalking {
    #[default]
    Inactive,
    Ready,
    Walking,
}

#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct WaterContact<'w, 's> {
    player: Query<'w, 's, (Entity, &'static Transform, &'static PlayerPhysics), With<Player>>,
    world: Res<'w, WorldState>,
    water: Option<Res<'w, WaterMap>>,
    colliders: Option<Res<'w, BuildingColliders>>,
    settings: Res<'w, PlayerSettings>,
}

impl WaterContact<'_, '_> {
    fn on_open_water(&self) -> Option<(Entity, bool)> {
        let (player, transform, physics) = self.player.single().ok()?;
        let pos = transform.translation;
        let water = self.water.as_ref()?;
        let feet_y = pos.y - self.settings.eye_height;
        Some((
            player,
            !self.world.player.fly_mode
                && physics.on_ground
                && water.is_water_at(pos.x, pos.z)
                && self
                    .colliders
                    .as_ref()
                    .and_then(|c| c.floor_height_at(pos.x, pos.z, feet_y, MAX_STEP_UP))
                    .is_none(),
        ))
    }
}

#[derive(Default)]
pub(crate) struct WaterTiming {
    player: Option<Entity>,
    previous: u64,
    deadline: u64,
}

impl WaterTiming {
    // The regeneration pass at 0x4879F0 charges one SP per five game minutes.
    fn advance(&mut self, player: Entity, ticks: u64) -> i16 {
        let last = self.previous;
        self.previous = ticks;
        if self.player.replace(player) != Some(player) || ticks < last {
            self.deadline = 0;
            return 0;
        }
        let interval = 5 * TICKS_PER_MINUTE;
        ((ticks / interval) - (last / interval)).min(i16::MAX as u64) as i16
    }

    // 0x4883EB compares strictly against the previous hit's deadline.
    fn hit_due(&mut self) -> bool {
        if self.previous <= self.deadline {
            return false;
        }
        self.deadline = self.previous + TICKS_PER_MINUTE / 2;
        true
    }
}

pub(crate) fn update_water_walking(
    contact: WaterContact,
    walking: Option<ResMut<WaterWalking>>,
    mut save: ResMut<ActiveSave>,
    mut party: ResMut<Party>,
    clock: Res<GameTime>,
    mut timing: Local<WaterTiming>,
    mut reactions: MessageWriter<Reaction>,
) {
    let Some(mut state) = walking else { return };
    let Some((player, on_water)) = contact.on_open_water() else {
        state.set_if_neq(WaterWalking::Inactive);
        return;
    };
    let now = clock.total_minutes();
    let cost = timing.advance(player, clock.ticks());
    let protected = save.party.buff(PartyBuff::WaterWalk, now).is_some_and(|buff| {
        let Some(i) = buff.caster else { return true };
        if on_water && cost > 0 {
            let member = &mut party.members[i];
            member.sp = member.sp.saturating_sub(cost).max(0);
            save.party.characters[i].sp = i32::from(member.sp);
        }
        party.members[i].sp > 0
    });
    state.set_if_neq(match (protected, on_water) {
        (false, _) => WaterWalking::Inactive,
        (true, false) => WaterWalking::Ready,
        (true, true) => WaterWalking::Walking,
    });
    if on_water && !protected && !clock.is_paused() && timing.hit_due() {
        for i in 0..party.members.len() {
            let amount = party.members[i].max_hp / 10;
            if amount > 0 {
                reactions.write(wound(&mut party, &mut save, i, amount, clock.ticks()));
            }
        }
    }
}

#[test]
fn water_timing_uses_game_ticks_and_resets_after_a_load() {
    let mut timer = WaterTiming::default();
    let player = Entity::from_bits(1);
    let at = 5 * TICKS_PER_MINUTE;
    assert_eq!(timer.advance(player, at - 1), 0);
    assert!(timer.hit_due());
    assert_eq!(timer.advance(player, at), 1);
    assert!(!timer.hit_due());
    timer.advance(player, at + 127);
    assert!(!timer.hit_due());
    timer.advance(player, at + 128);
    assert!(timer.hit_due());
    assert_eq!(timer.advance(player, at * 4), 3);
    assert_eq!(timer.advance(player, at), 0);
    assert!(timer.hit_due());
    assert_eq!(timer.advance(Entity::from_bits(2), at * 4), 0);
    assert!(timer.hit_due());
}

#[test]
fn shoreline_blocks_walking_in_but_allows_jumping_in_and_walking_out() {
    use super::{PlayerKeyBindings, SpeedMultiplier, input::player_movement};
    use crate::{mm6::game::ui::UiState, system::config::GameConfig};
    use bevy::window::{CursorOptions, PrimaryWindow};

    let mut app = App::new();
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_secs_f32(1. / 60.));
    let mut water = WaterMap {
        cells: vec![false; 128 * 128],
    };
    water.cells[63 * 128 + 64] = true;
    app.insert_resource(time)
        .insert_resource(water)
        .init_resource::<WaterWalking>()
        .init_resource::<UiState>()
        .init_resource::<WorldState>()
        .init_resource::<PlayerSettings>()
        .init_resource::<GameConfig>()
        .init_resource::<SpeedMultiplier>()
        .init_resource::<PlayerKeyBindings>()
        .init_resource::<ButtonInput<KeyCode>>()
        .add_systems(Update, player_movement);
    app.world_mut().resource_mut::<GameConfig>().mouse_look = false;
    app.world_mut().spawn((PrimaryWindow, CursorOptions::default()));
    let player = app
        .world_mut()
        .spawn((
            Player,
            Transform::default(),
            PlayerPhysics {
                on_ground: true,
                ..default()
            },
        ))
        .id();
    let step = |app: &mut App, key| {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(key);
        app.update();
        app.world().get::<Transform>(player).unwrap().translation.z
    };
    assert_eq!(step(&mut app, KeyCode::ArrowUp), 0.);
    step(&mut app, KeyCode::KeyX);
    assert!(step(&mut app, KeyCode::ArrowUp) < 0.);
    app.world_mut().get_mut::<PlayerPhysics>(player).unwrap().on_ground = true;
    // Backpedaling covers half the distance of the forward run.
    assert!(step(&mut app, KeyCode::ArrowDown) < 0.);
    assert_eq!(step(&mut app, KeyCode::ArrowDown), 0.);
    app.insert_resource(WaterWalking::Ready);
    assert!(step(&mut app, KeyCode::ArrowUp) < 0.);
}
