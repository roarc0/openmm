//! Shared decoration entity spawning (directional, animated, static).

use std::collections::HashMap;
use std::sync::Arc;

use bevy::prelude::*;

use openmm_data::provider::decorations::DecorationEntry;

use crate::mm6::game::InGame;
use crate::mm6::game::interaction::{DecorationInfo, DecorationTrigger};
use crate::mm6::game::rendering::lighting::{DecorationLight, decoration_point_light};
use crate::mm6::game::sprites::material::SpriteMaterial;
use crate::mm6::game::sprites::{
    AnimationState, Billboard, DecorFlicker, EntityKind, FacingYaw, SelfLit, WorldEntity, apply_shadow_config,
    loading::{self as sprites, AlphaMask, SpriteSheet},
};

use super::{SpawnCtx, WorldObstacle};
use crate::mm6::game::actors::collision_radius_from_sprite_width;

/// Cached static decoration materials: sprite name → (material, mesh, w, h, mask).
pub type DecSpriteCache = HashMap<String, (Handle<SpriteMaterial>, Handle<Mesh>, f32, f32, Arc<AlphaMask>)>;

/// Spawn a decoration entity (directional, animated, or static).
///
/// `dec_pos` is the ground-level position in Bevy coords (from `mm6_position_to_bevy`).
/// Returns the entity ID, or `None` if sprites fail to load.
pub fn spawn_decoration(
    commands: &mut Commands,
    ctx: &mut SpawnCtx,
    dec: &DecorationEntry,
    dec_pos: Vec3,
    parent: Option<Entity>,
    dec_sprite_cache: &mut DecSpriteCache,
) -> Option<Entity> {
    if dec.is_directional {
        spawn_directional(commands, ctx, dec, dec_pos, parent)
    } else if dec.num_frames > 1 {
        spawn_animated(commands, ctx, dec, dec_pos, parent)
    } else {
        spawn_static(commands, ctx, dec, dec_pos, parent, dec_sprite_cache)
    }
}

/// Directional decoration (ships' lanterns, oriented signs, etc.).
fn spawn_directional(
    commands: &mut Commands,
    ctx: &mut SpawnCtx,
    dec: &DecorationEntry,
    dec_pos: Vec3,
    parent: Option<Entity>,
) -> Option<Entity> {
    let key = &dec.sprite_name;
    let is_selflit = dec.light_radius > 0;

    let (dirs, dir_masks, px_w, px_h) = sprites::load_decoration_directions(
        key,
        ctx.game_assets.assets(),
        ctx.images,
        ctx.sprite_materials,
        &mut Some(ctx.sprite_cache),
        is_selflit,
    );
    if px_w == 0.0 {
        return None;
    }

    let lod = ctx.game_assets.lod();
    let dsft_scale = lod.dsft_scale_for_group(key);
    let (sw, sh) = (px_w * dsft_scale, px_h * dsft_scale);
    let pos = dec_pos + Vec3::new(0.0, sh / 2.0, 0.0);

    let ent = commands
        .spawn((
            Name::new(format!("decoration:{}", key)),
            Mesh3d(ctx.meshes.add(Rectangle::new(sw, sh))),
            MeshMaterial3d(dirs[0].clone()),
            Transform::from_translation(pos),
            WorldEntity,
            EntityKind::Decoration,
            Billboard,
            AnimationState::Idle,
            SpriteSheet::new(vec![vec![dirs]], vec![(sw, sh)], vec![vec![dir_masks]]),
            FacingYaw(dec.facing_yaw),
            InGame,
        ))
        .id();

    apply_shadow_config(commands, ent, ctx.billboard_shadows);
    attach_common(commands, ent, dec, pos, 0.0, 0.0, None);
    if !dec.no_block_movement {
        commands.entity(ent).insert(WorldObstacle {
            radius: collision_radius_from_sprite_width(sw),
        });
    }
    attach_light_as_child(commands, ent, dec);

    if let Some(p) = parent {
        commands.entity(p).add_child(ent);
    }

    Some(ent)
}

pub(crate) fn animation(
    dec: &DecorationEntry,
    assets: &crate::mm6::assets::GameAssets,
    cache: &mut sprites::SpriteCache,
    images: &mut Assets<Image>,
    materials: &mut Assets<SpriteMaterial>,
) -> Option<sprites::SpriteFrames> {
    let key = &dec.sprite_name;
    let id = (key.clone(), dec.declist_id, dec.light_radius > 0);
    if let Some(frames) = cache.animations.get(&id) {
        return Some(frames.clone());
    }
    let lod = assets.lod();
    let frame_sprites = lod.billboard_animation_frames(key, dec.declist_id);
    if frame_sprites.is_empty() {
        return None;
    }
    let (w, h) = frame_sprites[0].dimensions();
    if w == 0.0 || h == 0.0 {
        return None;
    }

    // Animated decorations are selflit if they have a ddeclist light or a luminous DSFT frame.
    let first = &frame_sprites[0];
    let is_selflit = dec.light_radius > 0 || (first.d_sft_frame.is_luminous() && first.d_sft_frame.light_radius > 0);

    let mut frame_mats = vec![];
    let mut frame_masks = vec![];
    for sprite in &frame_sprites {
        let rgba = sprite.image.to_rgba8();
        let (mat, msk) = sprites::sprite_to_material_with_mask(rgba, images, materials, is_selflit);
        frame_mats.push(std::array::from_fn(|_| mat.clone()));
        frame_masks.push(std::array::from_fn(|_| msk.clone()));
    }

    let frames = (frame_mats, frame_masks, w, h);
    cache.animations.insert(id, frames.clone());
    Some(frames)
}

/// Animated decoration (campfires, braziers, flame torches).
fn spawn_animated(
    commands: &mut Commands,
    ctx: &mut SpawnCtx,
    dec: &DecorationEntry,
    dec_pos: Vec3,
    parent: Option<Entity>,
) -> Option<Entity> {
    let key = &dec.sprite_name;
    let (frame_mats, frame_masks, w, h) =
        animation(dec, ctx.game_assets, ctx.sprite_cache, ctx.images, ctx.sprite_materials)?;
    let pos = dec_pos + Vec3::new(0.0, h / 2.0, 0.0);
    let mut sheet = SpriteSheet::new(vec![frame_mats], vec![(w, h)], vec![frame_masks]);
    sheet.frame_duration = dec.frame_duration;

    let ent = commands
        .spawn((
            Name::new(format!("decoration:{}", key)),
            Mesh3d(ctx.meshes.add(Rectangle::new(w, h))),
            MeshMaterial3d(sheet.states[0][0][0].clone()),
            Transform::from_translation(pos),
            WorldEntity,
            EntityKind::Decoration,
            Billboard,
            AnimationState::Idle,
            sheet,
            InGame,
        ))
        .id();

    apply_shadow_config(commands, ent, ctx.billboard_shadows);
    attach_common(commands, ent, dec, pos, 0.0, 0.0, None);
    // Animated flames don't get DecorFlicker — frame cycling IS the visual effect.
    if !dec.no_block_movement {
        commands.entity(ent).insert(WorldObstacle {
            radius: collision_radius_from_sprite_width(w),
        });
    }

    // ddeclist light handled by attach_light_as_child.
    attach_light_as_child(commands, ent, dec);

    // DSFT-luminous animated decorations (campfires) carry light radius in the DSFT frame.
    if dec.light_radius == 0 {
        let dsft_lr = ctx.game_assets.lod().billboard_luminous_light_radius(dec.declist_id);
        if dsft_lr > 0 {
            attach_light(commands, ent, dec, DecorationLight::AnimatedDsft(dsft_lr));
        }
    }

    if let Some(p) = parent {
        commands.entity(p).add_child(ent);
    }

    Some(ent)
}

/// Static single-frame decoration (trees, rocks, signs, sconces).
fn spawn_static(
    commands: &mut Commands,
    ctx: &mut SpawnCtx,
    dec: &DecorationEntry,
    dec_pos: Vec3,
    parent: Option<Entity>,
    cache: &mut DecSpriteCache,
) -> Option<Entity> {
    let key = &dec.sprite_name;
    let lod = ctx.game_assets.lod();
    let dsft_lr = lod.billboard_luminous_light_radius(dec.declist_id);
    let is_selflit = dec.light_radius > 0 || dsft_lr > 0;

    let (mat, quad, w, h, mask) = if let Some((m, q, w, h, msk)) = cache.get(key) {
        (m.clone(), q.clone(), *w, *h, msk.clone())
    } else {
        let sprite = lod.billboard(key, dec.declist_id)?;
        let (w, h) = sprite.dimensions();
        if w == 0.0 || h == 0.0 {
            return None;
        }
        let rgba = sprite.image.to_rgba8();
        let (m, msk) = sprites::sprite_to_material_with_mask(rgba, ctx.images, ctx.sprite_materials, is_selflit);
        let q = ctx.meshes.add(Rectangle::new(w, h));
        cache.insert(key.clone(), (m.clone(), q.clone(), w, h, msk.clone()));
        (m, q, w, h, msk)
    };

    let pos = dec_pos + Vec3::new(0.0, h / 2.0, 0.0);
    let ent = commands
        .spawn((
            Name::new(format!("decoration:{}", key)),
            Mesh3d(quad),
            MeshMaterial3d(mat),
            Transform::from_translation(pos),
            WorldEntity,
            EntityKind::Decoration,
            Billboard,
            InGame,
        ))
        .id();

    apply_shadow_config(commands, ent, ctx.billboard_shadows);
    attach_common(commands, ent, dec, pos, w / 2.0, h / 2.0, Some(mask));
    if !dec.no_block_movement {
        commands.entity(ent).insert(WorldObstacle {
            radius: collision_radius_from_sprite_width(w),
        });
    }

    // DecorFlicker for statics with a flicker rate.
    if dec.flicker_rate > 0.0 {
        let phase = (pos.x * 0.137 + pos.z * 0.031).abs().fract();
        commands.entity(ent).insert(DecorFlicker::new(dec.flicker_rate, phase));
    }

    // Light: ddeclist first, then DSFT luminous.
    attach_light_as_child(commands, ent, dec);
    if dec.light_radius == 0 && dsft_lr > 0 {
        attach_light(commands, ent, dec, DecorationLight::StaticDsft(dsft_lr));
    }

    if let Some(p) = parent {
        commands.entity(p).add_child(ent);
    }

    Some(ent)
}

/// Attach components common to all decoration types.
fn attach_common(
    commands: &mut Commands,
    ent: Entity,
    dec: &DecorationEntry,
    pos: Vec3,
    half_w: f32,
    half_h: f32,
    mask: Option<Arc<AlphaMask>>,
) {
    commands
        .entity(ent)
        .insert(DecorationInfo::from_entry(dec, pos, half_w, half_h, mask));

    if dec.sound_id != 0 && (dec.sound_on_dawn || dec.sound_on_dusk) {
        let [x, y, z] = dec.position;
        commands
            .entity(ent)
            .insert(crate::mm6::game::sound::decoration_sounds::DecorationCue {
                id: dec.sound_id,
                dawn: dec.sound_on_dawn,
                dusk: dec.sound_on_dusk,
                position: crate::mm6::game::map::coords::mm6_position_to_bevy(x, y, z).into(),
            });
    }

    if dec.trigger_radius > 0 && dec.event_id > 0 {
        commands
            .entity(ent)
            .insert(DecorationTrigger::new(dec.event_id as u16, dec.trigger_radius as f32));
    }
}

/// Attach a ddeclist point light as a child entity + SelfLit marker.
fn attach_light_as_child(commands: &mut Commands, ent: Entity, dec: &DecorationEntry) {
    if dec.light_radius > 0 {
        attach_light(commands, ent, dec, DecorationLight::Ddeclist(dec.light_radius));
    }
}

fn attach_light(commands: &mut Commands, ent: Entity, dec: &DecorationEntry, source: DecorationLight) {
    let light = decoration_point_light(source);
    let base = light.intensity;
    let mut child = commands.spawn(light);
    if dec.flicker_rate > 0. || dec.num_frames > 1 {
        child.insert(crate::mm6::game::rendering::flame::Flame::new(
            base,
            dec.position,
            dec.flicker_rate,
        ));
    }
    let id = child.id();
    commands.entity(ent).add_child(id).insert(SelfLit);
}
