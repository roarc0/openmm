//! Recreate summoned groups before applying saved actor snapshots.
use crate::{
    assets::GameAssets,
    game::{
        map::indoor::monster_params,
        save::{ActiveSave, actors::Origin},
        spawn::{SpawnCtx, actor::spawn_actor},
        sprites::{loading::SpriteCache, material::SpriteMaterial},
        state::WorldState,
    },
    system::config::GameConfig,
};
use bevy::prelude::*;

#[derive(Resource, Default)]
pub(super) struct Cursor {
    map: String,
    next: usize,
}
pub(super) fn reset(mut cursor: ResMut<Cursor>, map: Res<crate::game::map::CurrentMap>) {
    cursor.map = map.0.to_string();
    cursor.next = 0;
}
pub(super) fn spawn(
    mut commands: Commands,
    mut cursor: ResMut<Cursor>,
    world: Res<WorldState>,
    save: Res<ActiveSave>,
    game: Res<GameAssets>,
    cfg: Res<GameConfig>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<SpriteMaterial>>,
    mut cache: Local<SpriteCache>,
) {
    let Some(groups) = world.game_vars.summons.get(&cursor.map) else {
        return;
    };
    if cursor.next >= groups.len() {
        return;
    }
    let mut ctx = SpawnCtx {
        actors: save.actors_on(&world.map.name),
        game_assets: &game,
        images: &mut images,
        meshes: &mut meshes,
        sprite_materials: &mut materials,
        sprite_cache: &mut cache,
        shadows: cfg.shadows,
        billboard_shadows: cfg.billboard_shadows,
        actor_shadows: cfg.actor_shadows,
    };
    for (index, group) in groups.iter().enumerate().skip(cursor.next) {
        match group.resolve(&cursor.map, game.assets()) {
            Ok(actors) => {
                for (member, actor) in actors.get_actors().iter().enumerate() {
                    let params = monster_params(actor, Origin::Summoned(index, member));
                    spawn_actor(&mut commands, &mut ctx, &params, None);
                }
            }
            Err(err) => warn!("Cannot summon group {index} on {}: {err}", cursor.map),
        }
    }
    cursor.next = groups.len();
}
