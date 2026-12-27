//! Recreate summoned groups before applying saved actor snapshots.
use crate::mm6::{
    assets::GameAssets,
    game::{
        map::indoor::monster_params,
        save::{ActiveSave, actors::Origin},
        spawn::{
            SpawnCtx,
            actor::{ActorKind, ActorSpawnParams, spawn_actor},
        },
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
    arena_spawned: bool,
}
pub(super) fn reset(mut cursor: ResMut<Cursor>, map: Res<crate::mm6::game::map::CurrentMap>) {
    cursor.map = map.0.to_string();
    cursor.next = 0;
    cursor.camps = 0;
    cursor.arena_spawned = false;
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
    let arena = save
        .arena()
        .filter(|_| cursor.map == "zarena.blv" && !cursor.arena_spawned);
    if cursor.next >= groups.len() && cursor.camps >= camps.len() && arena.is_none() {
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
    if let Some(fight) = arena {
        spawn_arena(&mut commands, &mut ctx, fight);
        cursor.arena_spawned = true;
    }
}

fn spawn_arena(commands: &mut Commands, ctx: &mut SpawnCtx, fight: &openmm_data::save::party::towns::Arena) {
    use crate::mm6::game::map::coords::mm6_position_to_bevy;
    let data = ctx.game_assets.data();
    let Some(db) = &data.houses else { return };
    for (slot, (&kind, &[x, y, z])) in fight.opponents.iter().zip(&db.services.arena_positions).enumerate() {
        let Some(index) = kind.checked_sub(1) else { continue };
        let Some(row) = data.monsters.by_monlist_id(index) else {
            continue;
        };
        let Some(entry) = openmm_data::provider::monster::resolve_entry(index, data, ctx.game_assets.assets()) else {
            continue;
        };
        // Arena opponents fight regardless of their normal allegiance and never yield loot.
        let mut combat = entry.combat;
        combat.hostile = true;
        combat.treasure = Default::default();
        let params = ActorSpawnParams {
            kind: ActorKind::Monster(combat),
            name: &row.display_name,
            standing_sprite: &entry.standing_sprite,
            walking_sprite: &entry.walking_sprite,
            attacking_sprite: &entry.attacking_sprite,
            dying_sprite: &entry.dying_sprite,
            variant: entry.variant,
            palette_id: entry.palette_id,
            ground_pos: mm6_position_to_bevy(x, y, z).into(),
            hp: row.hp,
            move_speed: f32::from(row.speed),
            sound_ids: entry.sound_ids,
            tether_distance: 0.,
            attack_range: f32::from(entry.to_hit_radius),
            aggro_range: entry.aggro_range,
            recovery_secs: entry.recovery_secs,
            can_fly: entry.can_fly,
            ai_type: &entry.ai_type,
            origin: Origin::Arena(slot),
            native: None,
            group_id: 0,
            hostile: true,
        };
        spawn_actor(commands, ctx, &params, None);
    }
}
