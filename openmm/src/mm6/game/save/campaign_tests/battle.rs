//! Headless party controls shared by staged dungeon encounters.
//! Position the camera in melee range, then use normal aim and recovery.
use super::*;
use crate::mm6::{
    game::{
        actors::{Actor, combat::ActorCombatPlugin, projectile},
        player::{
            Player,
            party::turns::{self, Round},
        },
        sound::effects::PlayUiSoundEvent,
    },
    screens::runtime::{ScreenActions, ScreenLayers},
};

pub(super) fn sync_positions(w: &mut World) {
    for (pos, mut global) in w
        .query_filtered::<(&Transform, &mut GlobalTransform), With<Actor>>()
        .iter_mut(w)
    {
        *global = GlobalTransform::from(*pos);
    }
}

pub(super) fn stage(app: &mut App) -> Entity {
    if !app.is_plugin_added::<ActorCombatPlugin>() {
        projectile::party_flights(app);
        app.add_plugins(ActorCombatPlugin)
            .insert_resource(State::new(GameState::Game))
            .init_resource::<crate::system::config::GameConfig>()
            .init_resource::<Round>()
            .add_message::<turns::Command>()
            .add_message::<PlayUiSoundEvent>()
            .add_message::<ScreenActions>()
            .add_systems(Update, turns::update);
    }
    let w = app.world_mut();
    w.insert_resource(ScreenLayers::default());
    w.resource_mut::<UiState>().mode = UiMode::World;
    w.spawn((Player, Transform::default())).id()
}

pub(super) fn face(w: &mut World, player: Entity, target: Entity) {
    let at = w.get::<Transform>(target).unwrap().translation;
    let height = w.resource::<PlayerSettings>().eye_height;
    let actor = w.get::<Actor>(target).unwrap();
    let eye = at + Vec3::new(0., height - actor.sprite_half_height, actor.collision_radius + 80.);
    *w.get_mut::<Transform>(player).unwrap() = Transform::from_translation(eye).looking_at(at, Vec3::Y);
}

pub(super) fn fight_carriers(app: &mut App, targets: &[Entity]) {
    let player = stage(app);
    sync_positions(app.world_mut());
    for &target in targets {
        face(app.world_mut(), player, target);
        // Carriers don't retaliate or heal here. Bound time without damage,
        // so native recovery and a tough opponent can extend the fight.
        let mut hp = app.world().get::<Actor>(target).unwrap().hp;
        while hp > 0 {
            for _ in 0..60 * 8 {
                let w = app.world_mut();
                w.resource_mut::<Time>()
                    .advance_by(std::time::Duration::from_millis(125));
                w.write_message(turns::Command::Attack(None));
                app.update();
                if app.world().get::<Actor>(target).unwrap().hp < hp {
                    break;
                }
            }
            let enemy = app.world().get::<Actor>(target).unwrap();
            assert!(enemy.hp < hp, "{} took no damage for 60s at {hp} HP", enemy.name);
            hp = enemy.hp;
        }
    }
    app.world_mut().despawn(player);
}
