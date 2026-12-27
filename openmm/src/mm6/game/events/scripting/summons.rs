//! Recreate summoned groups before applying saved actor snapshots.
use crate::mm6::{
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
    camps: usize,
}
pub(super) fn reset(mut cursor: ResMut<Cursor>, map: Res<crate::mm6::game::map::CurrentMap>) {
    cursor.map = map.0.to_string();
    cursor.next = 0;
    cursor.camps = 0;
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
    let groups = world.game_vars.summons.get(&cursor.map).map_or(&[][..], Vec::as_slice);
    let camps = save.camps(&cursor.map);
    if cursor.next >= groups.len() && cursor.camps >= camps.len() {
        return;
    }
    let mut ctx = SpawnCtx {
        actors: save.actors_on(&world.map.name),
        game_assets: &game,
        images: &mut images,
        meshes: &mut meshes,
        sprite_materials: &mut materials,
        sprite_cache: &mut cache,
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
    for (index, camp) in camps.iter().enumerate().skip(cursor.camps) {
        if let Ok(actors) = camp.resolve(&cursor.map, game.assets()) {
            for (member, actor) in actors.get_actors().iter().enumerate() {
                let params = monster_params(actor, Origin::Ambush(index, member));
                spawn_actor(&mut commands, &mut ctx, &params, None);
            }
        }
    }
    cursor.camps = camps.len();
}
