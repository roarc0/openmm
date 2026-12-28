//! Sprite loading and resolution for world entities.
//!
//! Resolves DSFT group IDs to sprite roots, loads directional sprite frames,
//! and provides the animation update system. Reusable by any entity type
//! (NPCs, monsters, decorations with animations).

use std::collections::HashMap;
use std::sync::Arc;

use bevy::prelude::*;
use image::DynamicImage;

use crate::mm6::game::actors::Actor;
use crate::mm6::game::player::PlayerCamera;
use crate::mm6::game::sprites::material::{SpriteMaterial, unlit_billboard_material};
use crate::mm6::game::sprites::{AnimationState, FacingYaw, billboard_face_yaw, quantize_billboard_yaw};
use openmm_data::Assets as DataAssets;

/// Pad an RGBA image to target dimensions, centered horizontally and bottom-aligned.
fn pad_sprite_image(rgba: image::RgbaImage, target_w: u32, target_h: u32) -> image::RgbaImage {
    if rgba.width() == target_w && rgba.height() == target_h {
        return rgba;
    }
    let mut padded = image::RgbaImage::new(target_w, target_h);
    let x_off = (target_w - rgba.width()) / 2;
    let y_off = target_h - rgba.height();
    let src_stride = rgba.width() as usize * 4;
    if src_stride != 0 {
        for (i, row) in rgba.as_raw().chunks_exact(src_stride).enumerate() {
            let at = ((y_off as usize + i) * target_w as usize + x_off as usize) * 4;
            padded.as_mut()[at..at + src_stride].copy_from_slice(row);
        }
    }
    padded
}

/// CPU-side 1-bit alpha mask for a sprite image. Used for pixel-accurate ray hit testing.
/// Built from the padded RGBA image at load time and kept in memory alongside the material.
pub struct AlphaMask {
    pub width: u32,
    pub height: u32,
    /// Row-major, true = opaque (alpha > 127).
    pub(crate) data: Vec<bool>,
}

impl AlphaMask {
    /// Build a mask from a padded RGBA sprite image. Pixels with alpha > 127 are opaque.
    pub fn from_image(img: &image::RgbaImage) -> Self {
        let data = openmm_data::image::sprite_alpha_mask(img.as_raw());
        Self {
            width: img.width(),
            height: img.height(),
            data,
        }
    }

    /// Construct an `AlphaMask` directly from raw boolean data (used in tests).
    #[cfg(test)]
    pub fn new(width: u32, height: u32, data: Vec<bool>) -> Self {
        Self { width, height, data }
    }

    /// Test whether a UV coordinate hits an opaque pixel. Both u and v in [0,1].
    /// UV is clamped to image bounds — never panics on out-of-range input.
    pub fn test(&self, u: f32, v: f32) -> bool {
        let x = (u * self.width as f32).clamp(0.0, (self.width - 1) as f32) as u32;
        let y = (v * self.height as f32).clamp(0.0, (self.height - 1) as f32) as u32;
        self.data[(y * self.width + x) as usize]
    }
}

type Directions = [Handle<SpriteMaterial>; 5];
type Masks = [Arc<AlphaMask>; 5];
pub(crate) type SpriteFrames = (Vec<Directions>, Vec<Masks>, f32, f32);
pub(crate) type SpriteGroups = HashMap<(String, bool), SpriteFrames>;
pub(crate) type ResidentGroups = HashMap<(String, bool), Arc<SpriteFrames>>;
type DecorationFrame = (Directions, Masks, f32, f32);

/// Cache complete groups so repeated frames and groups longer than six
/// frames survive preloading with their original material and hit masks.
#[derive(Resource, Default, Clone)]
pub struct SpriteCache {
    hit_roots: HashMap<u16, Option<String>>,
    scales: HashMap<String, f32>,
    pub(crate) groups: SpriteGroups,
    // Snapshot only while decoding a neighbor. Keep live handles separate
    // from scratch handles even when their numeric asset IDs coincide.
    pub(crate) resident: ResidentGroups,
    pub(crate) reused: SpriteGroups,
    decorations: HashMap<(String, bool), DecorationFrame>,
    pub(crate) animations: HashMap<(String, u16, bool), SpriteFrames>,
}

impl SpriteCache {
    pub(crate) fn scale(&mut self, assets: &DataAssets, root: &str) -> f32 {
        *self
            .scales
            .entry(root.to_owned())
            .or_insert_with(|| assets.lod().dsft_scale_for_group(root))
    }

    /// Worker-local asset indices are only valid in the scratch stores.
    pub(crate) fn remap_materials(&mut self, mut remap: impl FnMut(&mut Handle<SpriteMaterial>)) {
        for (frames, ..) in self.groups.values_mut().chain(self.animations.values_mut()) {
            frames.iter_mut().flatten().for_each(&mut remap);
        }
        for (directions, ..) in self.decorations.values_mut() {
            directions.iter_mut().for_each(&mut remap);
        }
    }

    /// Pre-decode a list of (sprite_root, variant) pairs into the cache.
    /// Call during loading screen to avoid decoding during gameplay.
    pub fn preload(
        &mut self,
        roots: &[(&str, u8, u16)],
        assets: &DataAssets,
        images: &mut Assets<Image>,
        materials: &mut Assets<SpriteMaterial>,
        selflit: bool,
    ) {
        for &(root, variant, palette_id) in roots {
            load_sprite_frames(
                root,
                assets,
                images,
                materials,
                &mut Some(self),
                variant,
                0,
                0,
                palette_id,
                selflit,
            );
        }
    }
}

/// Build a cache key for a sprite root with optional variant, minimum size, and palette.
/// Format: "root", "root@v2", "root@v2p223", "root@64x128", "root@64x128@v2", "root@64x128@v2p223"
/// Even base monsters can override the palette in a sprite header.
fn cache_key(root: &str, variant: u8, min_w: u32, min_h: u32, palette_id: u16) -> String {
    let has_size = min_w > 0 || min_h > 0;
    let has_variant = variant > 1 || palette_id > 0;
    let has_palette = palette_id > 0;
    match (has_size, has_variant, has_palette) {
        (false, false, _) => root.to_string(),
        (false, true, false) => format!("{}@v{}", root, variant),
        (false, true, true) => format!("{}@v{}p{}", root, variant, palette_id),
        (true, false, _) => format!("{}@{}x{}", root, min_w, min_h),
        (true, true, false) => format!("{}@{}x{}@v{}", root, min_w, min_h, variant),
        (true, true, true) => format!("{}@{}x{}@v{}p{}", root, min_w, min_h, variant, palette_id),
    }
}

/// Preloaded sprite frames for an entity.
/// `states[state_idx][frame_idx]` = array of 5 material handles (directions 0-4).
#[derive(Component)]
pub struct SpriteSheet {
    /// states[0]=standing, states[1]=walking (if available)
    pub states: Vec<Vec<[Handle<SpriteMaterial>; 5]>>,
    /// Width and height per state (sprites can differ between standing/walking).
    pub state_dimensions: Vec<(f32, f32)>,
    // Actor quads are unique per entity. Retain the unscaled dimensions
    // for exact restoration and for the collision-independent foot anchor.
    shrink_divisor: i16,
    /// Per-state, per-frame, per-direction alpha masks (parallel to `states`).
    pub state_masks: Vec<Vec<[Arc<AlphaMask>; 5]>>,
    /// The alpha mask for the currently displayed (state, frame, direction). Updated by update_sprite_sheets.
    pub current_mask: Option<Arc<AlphaMask>>,
    pub current_frame: usize,
    pub current_state: usize,
    pub frame_timer: f32,
    pub frame_duration: f32,
    /// Last applied (state, frame, direction) -- skip material swap when unchanged.
    last_applied: (usize, usize, usize),
}

impl SpriteSheet {
    pub(crate) fn display_bounds(&self, center: Vec3) -> Option<(Vec3, f32, f32)> {
        let &(width, height) = self.state_dimensions.get(self.current_state)?;
        // Both 433D7C and 46B58F use a truncated 16.16 reciprocal.
        let scale = (65536 / i32::from(self.shrink_divisor)) as f32 / 65536.;
        let offset = height * (1. - scale) * 0.5;
        Some((center - Vec3::Y * offset, width * scale, height * scale))
    }

    fn resize_actor(&mut self, mesh: &mut Mesh, divisor: i16) {
        self.shrink_divisor = divisor;
        if let Some((offset, width, height)) = self.display_bounds(Vec3::ZERO) {
            *mesh = Mesh::from(Rectangle::new(width, height)).translated_by(offset);
        }
    }

    pub fn new(
        states: Vec<Vec<[Handle<SpriteMaterial>; 5]>>,
        state_dimensions: Vec<(f32, f32)>,
        state_masks: Vec<Vec<[Arc<AlphaMask>; 5]>>,
    ) -> Self {
        Self {
            states,
            state_dimensions,
            shrink_divisor: 1,
            state_masks,
            current_mask: None,
            current_frame: 0,
            current_state: 0,
            frame_timer: 0.0,
            frame_duration: 0.15,
            last_applied: (usize::MAX, usize::MAX, usize::MAX),
        }
    }
}

/// Load a complete entity's sprite set (standing + walking + attacking + dying) using the cache.
/// Returns (states, state_masks, quad_width, quad_height) where the quad uses the max
/// dimensions across all states so none gets stretched.
/// State indices: 0=standing, 1=walking, 2=attacking, 3=dying.
/// `palette_id` is the DSFT palette for this variant —
/// when non-zero, used directly for palette swap instead of
/// the offset-from-sprite-header approach (which uses a different numbering).
pub fn load_entity_sprites(
    standing_root: &str,
    walking_root: &str,
    attacking_root: &str,
    dying_root: &str,
    monster_id: u16,
    assets: &DataAssets,
    images: &mut Assets<Image>,
    materials: &mut Assets<SpriteMaterial>,
    cache: &mut Option<&mut SpriteCache>,
    variant: u8,
    palette_id: u16,
    selflit: bool,
) -> (
    Vec<Vec<[Handle<SpriteMaterial>; 5]>>,
    Vec<Vec<[Arc<AlphaMask>; 5]>>,
    f32,
    f32,
) {
    // Load walking first (usually wider) to get target dimensions
    let (walking, walking_masks, ww, wh) = load_sprite_frames(
        walking_root,
        assets,
        images,
        materials,
        cache,
        variant,
        0,
        0,
        palette_id,
        selflit,
    );

    // Load standing, padded to at least walking dimensions
    let (standing, standing_masks, sw, sh) = load_sprite_frames(
        standing_root,
        assets,
        images,
        materials,
        cache,
        variant,
        ww as u32,
        wh as u32,
        palette_id,
        selflit,
    );
    if standing.is_empty() {
        return (Vec::new(), Vec::new(), 0.0, 0.0);
    }

    let qw = sw.max(ww);
    let qh = sh.max(wh);

    // If standing is larger than walking, reload walking padded to match
    let (walking, walking_masks) = if !walking.is_empty() && (sw > ww || sh > wh) {
        let (padded, padded_masks, _, _) = load_sprite_frames(
            walking_root,
            assets,
            images,
            materials,
            cache,
            variant,
            qw as u32,
            qh as u32,
            palette_id,
            selflit,
        );
        (padded, padded_masks)
    } else {
        (walking, walking_masks)
    };

    // Load attacking animation (state 2), padded to the unified quad size.
    let (attacking, attacking_masks, _, _) = load_sprite_frames(
        attacking_root,
        assets,
        images,
        materials,
        cache,
        variant,
        qw as u32,
        qh as u32,
        palette_id,
        selflit,
    );

    // Load dying animation (state 3), padded to the unified quad size.
    let (dying, dying_masks, _, _) = load_sprite_frames(
        dying_root, assets, images, materials, cache, variant, qw as u32, qh as u32, palette_id, selflit,
    );

    // Keep indexes stable even when a monster lacks one of these actions.
    let mut states = vec![standing, walking, attacking, dying];
    let mut state_masks = vec![standing_masks, walking_masks, attacking_masks, dying_masks];
    let resolve_hit = || {
        let id = monster_id.checked_sub(1)?;
        let desc = assets.data().monlist.get(usize::from(id))?;
        openmm_data::provider::monster::resolve_sprite_group(&desc.sprite_names[4], &assets.data().dsft, assets)
            .map(|(root, _)| root)
    };
    let root = match cache.as_mut() {
        Some(cache) => cache.hit_roots.entry(monster_id).or_insert_with(resolve_hit).clone(),
        None => resolve_hit(),
    };
    if let Some(root) = root {
        let (hit, masks, _, _) = load_sprite_frames(
            &root, assets, images, materials, cache, variant, qw as u32, qh as u32, palette_id, selflit,
        );
        states.push(hit);
        state_masks.push(masks);
    }
    (states, state_masks, qw, qh)
}

/// Load sprite frames for a single animation (e.g. standing or walking).
///
/// Without a DSFT palette, variants above 1 offset the header palette.
/// `min_w`/`min_h` enforce minimum padding dimensions (used to pad standing
/// sprites to match walking sprite size). Pass 0 for no minimum.
/// `palette_id` is the DSFT palette — when non-zero, used directly.
pub fn load_sprite_frames(
    root: &str,
    assets: &DataAssets,
    images: &mut Assets<Image>,
    materials: &mut Assets<SpriteMaterial>,
    cache: &mut Option<&mut SpriteCache>,
    variant: u8,
    min_w: u32,
    min_h: u32,
    palette_id: u16,
    selflit: bool,
) -> SpriteFrames {
    // Digits can belong to a frame group (root + a0) or an exact image.
    // Try the complete root first and let the prefix fallback handle extra suffixes.
    let key = (cache_key(root, variant, min_w, min_h, palette_id), selflit);
    if let Some(cache) = cache.as_mut() {
        if let Some(group) = cache.groups.get(&key).or_else(|| cache.reused.get(&key)) {
            return group.clone();
        }
        if let Some(group) = cache.resident.remove(&key) {
            cache.reused.insert(key, (*group).clone());
            return (*group).clone();
        }
    }

    // Try progressively shorter root names (e.g. "gobla" -> "gobl" -> "gob")
    let mut try_root = root;
    while try_root.len() >= 3 {
        let group = decode_sprite_frames(
            try_root, assets, images, materials, variant, min_w, min_h, palette_id, selflit,
        );
        if !group.0.is_empty() {
            if let Some(cache) = cache.as_mut() {
                cache.groups.insert(key, group.clone());
            }
            return group;
        }
        try_root = &try_root[..try_root.len() - 1];
    }
    let missing = (Vec::new(), Vec::new(), 0.0, 0.0);
    if let Some(cache) = cache.as_mut() {
        cache.groups.insert(key, missing.clone());
    }
    missing
}

/// Convert an RGBA sprite image into a billboard material and alpha mask.
/// Centralises the rgba→mask→texture→material pipeline used by every sprite spawn site.
pub fn sprite_to_material_with_mask(
    rgba: image::RgbaImage,
    images: &mut bevy::prelude::Assets<Image>,
    materials: &mut bevy::prelude::Assets<SpriteMaterial>,
    selflit: bool,
) -> (bevy::prelude::Handle<SpriteMaterial>, Arc<AlphaMask>) {
    let mask = Arc::new(AlphaMask::from_image(&rgba));
    let tex = images.add(crate::mm6::assets::rgba8_to_bevy_image(rgba));
    let mat = materials.add(unlit_billboard_material(tex, selflit));
    (mat, mask)
}

/// Keep the full logical quad and hit mask. The GPU only needs one
/// transparent texel at each padded edge because the sampler clamps there.
/// Unpadded edges (including the feet) retain the original edge pixels.
fn frame_material(
    src: image::RgbaImage,
    width: u32,
    height: u32,
    images: &mut Assets<Image>,
    materials: &mut Assets<SpriteMaterial>,
    selflit: bool,
) -> (Handle<SpriteMaterial>, Arc<AlphaMask>) {
    let extra = width - src.width();
    let w = src.width() + extra.min(2);
    let h = src.height() + (height - src.height()).min(1);
    let rgba = pad_sprite_image(src, w, h);
    let full_size = (w, h) == (width, height) || w == 0 || h == 0;
    let covered = AlphaMask::from_image(&rgba);
    let mut image = crate::mm6::assets::rgba8_to_bevy_image(rgba);
    // Keep nearby actors pixel-sharp and smooth distant ones. Compact frames
    // rely on clamp-to-edge for the transparent padding outside their UVs.
    image.sampler = bevy::image::ImageSampler::Descriptor(bevy::image::ImageSamplerDescriptor {
        mag_filter: bevy::image::ImageFilterMode::Nearest,
        min_filter: bevy::image::ImageFilterMode::Linear,
        ..default()
    });
    let mut mat = unlit_billboard_material(images.add(image), selflit);
    if full_size {
        return (materials.add(mat), Arc::new(covered));
    }

    let left = (width - w) / 2;
    let top = height - h;
    let mut mask = AlphaMask {
        width,
        height,
        data: vec![false; width as usize * height as usize],
    };
    for (row, pixels) in covered.data.chunks_exact(w as usize).enumerate() {
        let start = (row + top as usize) * width as usize + left as usize;
        mask.data[start..start + pixels.len()].copy_from_slice(pixels);
    }

    let size = Vec2::new(w as f32, h as f32);
    mat.base.uv_transform = bevy::math::Affine2::from_scale_angle_translation(
        Vec2::new(width as f32, height as f32) / size,
        0.,
        -Vec2::new(left as f32, top as f32) / size,
    );
    (materials.add(mat), Arc::new(mask))
}

/// Decode sprite frames from the LOD, apply variant tinting, and pad to uniform size.
/// When `palette_id > 0`, uses the DSFT palette directly
/// (sprite file header palettes use a different numbering system).
fn decode_sprite_frames(
    root: &str,
    assets: &DataAssets,
    images: &mut Assets<Image>,
    materials: &mut Assets<SpriteMaterial>,
    variant: u8,
    min_w: u32,
    min_h: u32,
    palette_id: u16,
    selflit: bool,
) -> SpriteFrames {
    // First pass: collect all raw sprites and find max dimensions.
    let mut raw_sprites: Vec<Vec<Option<DynamicImage>>> = Vec::new();
    let mut max_w = min_w;
    let mut max_h = min_h;

    // Some dying sprites are stored as a single image with no frame/direction
    // suffix (e.g. "arc1diq" — the DSFT sprite_name IS the file name). Detect
    // this by attempting to load the root itself before the frame-letter loop.
    let decode = |name: &str| {
        let lod = assets.lod();
        if palette_id > 0
            && let Some(img) = lod.sprite_with_palette(name, palette_id)
        {
            return Some(img);
        }
        lod.sprite(name)
    };
    let root_lower = root.to_lowercase();
    if !assets.lod_contains("sprites", &format!("{}a0", root_lower))
        && !assets.lod_contains("sprites", &format!("{}a", root_lower))
        && let Some(root_img) = decode(root)
    {
        // A single-angle group can hold many images and repeat a frame.
        // Follow the indexed DSFT order rather than synthesizing filenames.
        let mut push = |img: DynamicImage| {
            max_w = max_w.max(img.width());
            max_h = max_h.max(img.height());
            raw_sprites.push(vec![Some(img), None, None, None, None]);
        };
        push(root_img);
        if let Some((first, rest)) = assets.data().dsft.group(root).split_first()
            && first.sprite_name().is_some_and(|name| name.eq_ignore_ascii_case(root))
            && first.is_image1()
            && rest.iter().all(|f| f.is_image1())
        {
            for frame in rest {
                if let Some(img) = frame.sprite_name().and_then(|name| decode(&name)) {
                    push(img);
                }
            }
        }
    } else {
        let directions_only = !assets.lod_contains("sprites", &format!("{root_lower}a0"))
            && assets.lod_contains("sprites", &format!("{root_lower}0"));
        for frame_char in b'a'..=b'f' {
            let frame_letter = frame_char as char;
            let test_nodir = if directions_only {
                root.to_string()
            } else {
                format!("{root}{frame_letter}")
            };
            let test0 = format!("{test_nodir}0");

            let has_frame = assets.lod_contains("sprites", &test0) || assets.lod_contains("sprites", &test_nodir);
            if !has_frame {
                break;
            }

            let mut dir_imgs: Vec<Option<DynamicImage>> = Vec::with_capacity(5);
            for dir in 0..5u8 {
                let name = format!("{test_nodir}{dir}");
                let img = if palette_id == 0 && variant > 1 {
                    load_sprite_with_palette_offset(assets, &name, &test_nodir, (variant - 1) as u16)
                } else if assets.lod_contains("sprites", &name) {
                    decode(&name)
                } else {
                    decode(&test_nodir)
                };
                if let Some(ref i) = img {
                    max_w = max_w.max(i.width());
                    max_h = max_h.max(i.height());
                }
                dir_imgs.push(img);
            }
            raw_sprites.push(dir_imgs);
            if directions_only {
                break;
            }
        }
    } // end else (multi-frame sprites)

    if raw_sprites.is_empty() || max_w == 0 {
        return (Vec::new(), Vec::new(), 0.0, 0.0);
    }

    // Second pass: pad to uniform size, build alpha masks, and create materials.
    let mut frames = Vec::new();
    let mut frame_masks: Vec<[Arc<AlphaMask>; 5]> = Vec::new();
    let fallback_mask = Arc::new(AlphaMask {
        width: 1,
        height: 1,
        data: vec![true],
    });
    for dir_imgs in raw_sprites {
        let mut dir_materials: [Handle<SpriteMaterial>; 5] = Default::default();
        let mut dir_masks: [Arc<AlphaMask>; 5] = std::array::from_fn(|_| fallback_mask.clone());
        for (dir, img_opt) in dir_imgs.into_iter().enumerate() {
            if let Some(img) = img_opt {
                let (mat, mask) = frame_material(img.into_rgba8(), max_w, max_h, images, materials, selflit);
                dir_materials[dir] = mat;
                dir_masks[dir] = mask;
            } else if dir > 0 {
                dir_materials[dir] = dir_materials[0].clone();
                dir_masks[dir] = dir_masks[0].clone();
            }
        }
        frames.push(dir_materials);
        frame_masks.push(dir_masks);
    }

    (frames, frame_masks, max_w as f32, max_h as f32)
}

/// Load a sprite with a palette offset applied (for monster variant palette swaps).
/// Reads the base sprite's palette_id from its header, adds the offset, and decodes
/// with the variant palette. Falls back to normal sprite() if palette not found.
fn load_sprite_with_palette_offset(
    assets: &DataAssets,
    name: &str,
    fallback: &str,
    palette_offset: u16,
) -> Option<DynamicImage> {
    // Try the primary name first, then the fallback (no-direction variant).
    // Use O(1) lod_contains to pick the name, then fetch bytes exactly once.
    let sprite_name = if assets.lod_contains("sprites", &name.to_lowercase()) {
        name
    } else if assets.lod_contains("sprites", &fallback.to_lowercase()) {
        fallback
    } else {
        return None;
    };

    // Read the base palette_id from the sprite header via openmm-data parser
    let sprite_data = assets
        .get_bytes(format!("sprites/{}", sprite_name.to_lowercase()))
        .ok()?;
    let base_palette_id = openmm_data::assets::image::sprite_palette_id(&sprite_data)?;
    let variant_palette_id = base_palette_id + palette_offset;

    // Try with variant palette, fall back to normal decode
    assets
        .lod()
        .sprite_with_palette(sprite_name, variant_palette_id)
        .or_else(|| assets.lod().sprite(sprite_name))
}

/// Update sprite sheets based on camera angle, entity facing, and animation state.
/// Works with Actor entities (NPCs/monsters) and directional decorations (FacingYaw).
/// Only processes visible entities within draw distance. Skips material swap when
/// the displayed (state, frame, direction) hasn't changed.
pub(in crate::mm6::game) fn update_sprite_sheets(
    round: Option<Res<crate::mm6::game::player::party::turns::Round>>,
    time: Res<Time>,
    cfg: Res<crate::system::config::GameConfig>,
    camera_query: Query<&GlobalTransform, With<PlayerCamera>>,
    mut query: Query<(
        &mut SpriteSheet,
        &mut MeshMaterial3d<SpriteMaterial>,
        &mut Transform,
        &GlobalTransform,
        &AnimationState,
        Option<&Actor>,
        Option<&FacingYaw>,
        &Visibility,
    )>,
    #[cfg(feature = "perf_log")] mut perf: ResMut<crate::mm6::screens::debug::perf_log::PerfCounters>,
) {
    #[cfg(feature = "perf_log")]
    let _start = crate::mm6::screens::debug::perf_log::perf_start();

    let Ok(camera_gt) = camera_query.single() else {
        return;
    };
    let cam_pos = camera_gt.translation();
    let cam_forward = camera_gt.forward().as_vec3();
    let dt = time.delta_secs();
    let walking = round.as_ref().is_none_or(|r| r.walking_allowed());

    for (mut sprites, mut mat_handle, mut transform, global_transform, anim_state, actor, facing_yaw, vis) in
        query.iter_mut()
    {
        #[cfg(feature = "perf_log")]
        {
            perf.sprite_iter += 1;
        }
        if *vis == Visibility::Hidden {
            continue;
        }
        let actor_pos = global_transform.translation();

        // Skip animation for entities far from camera
        if cam_pos.distance_squared(actor_pos) > cfg.draw_distance * cfg.draw_distance {
            continue;
        }
        #[cfg(feature = "perf_log")]
        {
            perf.sprite_visible += 1;
        }

        let state_idx = match anim_state {
            AnimationState::Hit if sprites.states.get(4).is_some_and(|frames| !frames.is_empty()) => 4,
            AnimationState::Attacking if sprites.states.len() > 2 && !sprites.states[2].is_empty() => 2,
            AnimationState::Dying | AnimationState::Dead
                if sprites.states.len() > 3 && !sprites.states[3].is_empty() =>
            {
                3
            }
            AnimationState::Walking if walking && sprites.states.len() > 1 && !sprites.states[1].is_empty() => 1,
            _ => 0,
        };
        // Dead corpses don't animate — skip all the update logic but keep current frame.
        let is_dead = *anim_state == AnimationState::Dead;
        let frame_count = sprites.states[state_idx].len();
        if frame_count == 0 {
            continue;
        }

        // Reset frame when state changes
        if state_idx != sprites.current_state {
            sprites.current_state = state_idx;
            sprites.current_frame = 0;
            sprites.frame_timer = 0.0;
        }

        // Dying and Dead share a sheet, so the state index need not change.
        if is_dead {
            sprites.current_frame = frame_count - 1;
        } else {
            // Advance animation timer; dying animation clamps on the last frame instead of looping.
            let one_shot = matches!(anim_state, AnimationState::Dying | AnimationState::Hit);
            sprites.frame_timer += dt;
            if sprites.frame_timer >= sprites.frame_duration {
                sprites.frame_timer -= sprites.frame_duration;
                let next = sprites.current_frame + 1;
                sprites.current_frame = if one_shot && next >= frame_count {
                    frame_count - 1 // hold last frame
                } else {
                    next % frame_count
                };
            }
        }

        // Pick directional frame based on camera angle relative to entity facing.
        // Actors use Actor.facing_yaw (updated by wander), decorations use FacingYaw (fixed from map).
        let entity_yaw = actor
            .map(|a| a.facing_yaw)
            .or_else(|| facing_yaw.map(|f| f.0))
            .unwrap_or(0.0);
        let raw_angle = billboard_face_yaw(cam_pos, cam_forward, actor_pos);
        // Use full-precision angle for direction selection (octant boundaries
        // matter) but quantized angle for the Transform rotation. 128 bins
        // per full turn ≈ 2.8° — imperceptible on a billboard, but prevents
        // tiny camera movements from dirtying every sprite's Transform.
        let camera_angle = quantize_billboard_yaw(raw_angle);
        let (direction, mirrored) = direction_for_angle(entity_yaw, raw_angle);

        // Only swap material when the displayed frame actually changed
        let current_key = (state_idx, sprites.current_frame, direction);
        if current_key != sprites.last_applied {
            sprites.last_applied = current_key;
            let new_mat = sprites.states[state_idx][sprites.current_frame][direction].clone();
            *mat_handle = MeshMaterial3d(new_mat);
            // Keep current_mask in sync with the displayed frame
            if state_idx < sprites.state_masks.len() && sprites.current_frame < sprites.state_masks[state_idx].len() {
                sprites.current_mask = Some(sprites.state_masks[state_idx][sprites.current_frame][direction].clone());
            }
            #[cfg(feature = "perf_log")]
            {
                perf.sprite_mat_swaps += 1;
            }
        }

        // Only write when value actually changed — writing Transform marks it dirty,
        // causing GlobalTransform propagation and render-world extraction every frame.
        let new_rot = Quat::from_rotation_y(camera_angle);
        if transform.rotation != new_rot {
            transform.rotation = new_rot;
            #[cfg(feature = "perf_log")]
            {
                perf.sprite_rot_writes += 1;
            }
        }
        // Scale only changes when mirrored octant flips (infrequent) — guard the write.
        let new_x_scale = if mirrored { -1.0 } else { 1.0 };
        if transform.scale.x != new_x_scale {
            transform.scale.x = new_x_scale;
            #[cfg(feature = "perf_log")]
            {
                perf.sprite_scale_writes += 1;
            }
        }
    }

    #[cfg(feature = "perf_log")]
    {
        perf.time_sprite_update_us += crate::mm6::screens::debug::perf_log::perf_elapsed_us(_start);
    }
}

pub use crate::shared::coords::direction_for_angle;

/// Load decoration directional sprites (e.g. "shp0"-"shp4").
/// Unlike NPC sprites, decoration directions use `{root}{direction}` naming
/// with no frame letters or animation — just 5 pre-rendered views.
/// Returns (materials_for_5_directions, width, height).
pub fn load_decoration_directions(
    root: &str,
    assets: &DataAssets,
    images: &mut Assets<Image>,
    materials: &mut Assets<SpriteMaterial>,
    cache: &mut Option<&mut SpriteCache>,
    selflit: bool,
) -> DecorationFrame {
    let key = (root.to_owned(), selflit);
    if let Some(frame) = cache.as_ref().and_then(|c| c.decorations.get(&key)) {
        return frame.clone();
    }

    // Load all direction sprites and find max dimensions
    let mut raw: Vec<Option<DynamicImage>> = Vec::with_capacity(5);
    let mut max_w = 0u32;
    let mut max_h = 0u32;
    for dir in 0..5u8 {
        let name = format!("{}{}", root, dir);
        let img = assets.lod().sprite(&name);
        if let Some(ref i) = img {
            max_w = max_w.max(i.width());
            max_h = max_h.max(i.height());
        }
        raw.push(img);
    }

    if max_w == 0 || raw[0].is_none() {
        return (
            Default::default(),
            std::array::from_fn(|_| {
                Arc::new(AlphaMask {
                    width: 1,
                    height: 1,
                    data: vec![true],
                })
            }),
            0.0,
            0.0,
        );
    }

    let fallback_mask = Arc::new(AlphaMask {
        width: 1,
        height: 1,
        data: vec![true],
    });
    let mut dirs: [Handle<SpriteMaterial>; 5] = Default::default();
    let mut dir_masks: [Arc<AlphaMask>; 5] = std::array::from_fn(|_| fallback_mask.clone());
    for (dir, img_opt) in raw.into_iter().enumerate() {
        if let Some(img) = img_opt {
            let (mat, mask) = frame_material(img.into_rgba8(), max_w, max_h, images, materials, selflit);
            dirs[dir] = mat;
            dir_masks[dir] = mask;
        } else if dir > 0 {
            dirs[dir] = dirs[0].clone();
            dir_masks[dir] = dir_masks[0].clone();
        }
    }

    let frame = (dirs, dir_masks, max_w as f32, max_h as f32);
    if let Some(cache) = cache.as_mut() {
        cache.decorations.insert(key, frame.clone());
    }
    frame
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turn_view_plays_attacks_and_holds_the_last_corpse_frame() {
        use crate::mm6::{
            GameState,
            game::{
                sprites::SpritesPlugin,
                state::GameTime,
                ui::{UiMode, UiState},
            },
            screens::runtime::ScreenLayers,
        };
        let mut app = App::new();
        app.add_plugins(SpritesPlugin)
            .insert_resource(State::new(GameState::Game))
            .init_resource::<crate::system::config::GameConfig>()
            .init_resource::<GameTime>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Time>()
            .init_resource::<ScreenLayers>()
            .insert_resource(UiState {
                mode: UiMode::TurnBattle,
                ..default()
            });
        let w = app.world_mut();
        #[cfg(feature = "perf_log")]
        w.init_resource::<crate::mm6::screens::debug::perf_log::PerfCounters>();
        let mut layers = w.resource_mut::<ScreenLayers>();
        let battle = crate::mm6::screens::load_screen("turnbattle").unwrap();
        layers.order.push(battle.id.clone());
        layers.screens.insert(battle.id.clone(), battle);
        w.resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(160));
        w.spawn((PlayerCamera, GlobalTransform::IDENTITY));
        let id = w
            .spawn((
                SpriteSheet::new(vec![vec![default(); 4]; 4], vec![], vec![]),
                MeshMaterial3d::<SpriteMaterial>::default(),
                Transform::from_xyz(0., 0., -100.),
                Visibility::Inherited,
                AnimationState::Attacking,
            ))
            .id();
        let frame = |w: &World| {
            let sheet = w.get::<SpriteSheet>(id).unwrap();
            (sheet.current_state, sheet.current_frame)
        };
        w.run_schedule(Update);
        assert_eq!(frame(w), (2, 1));
        w.run_schedule(Update);
        assert_eq!(frame(w), (2, 2));
        w.entity_mut(id).insert(AnimationState::Dying);
        w.run_schedule(Update);
        assert_eq!(frame(w), (3, 1));
        w.entity_mut(id).insert(AnimationState::Dead);
        w.run_schedule(Update);
        assert_eq!(frame(w), (3, 3));
    }

    fn assert_frame_pixels(expected: &image::RgbaImage, image: &Image, uv: bevy::math::Affine2) {
        let pixels = image.data.as_ref().unwrap();
        let size = Vec2::new(expected.width() as f32, expected.height() as f32);
        for (x, y, pixel) in expected.enumerate_pixels() {
            let at = uv.transform_point2((Vec2::new(x as f32, y as f32) + 0.5) / size);
            let u = ((at.x * image.width() as f32) as u32).min(image.width() - 1);
            let v = ((at.y * image.height() as f32) as u32).min(image.height() - 1);
            let start = ((v * image.width() + u) * 4) as usize;
            assert_eq!(&pixels[start..start + 4], &pixel.0, "texel {x},{y}");
        }
    }

    #[test]
    fn compact_frames_preserve_texels_feet_and_picking() {
        let mut images = Assets::default();
        let mut materials = Assets::default();
        let src = image::RgbaImage::from_fn(3, 2, |x, y| {
            image::Rgba([1, x as u8, y as u8, if x == 1 { 0 } else { 255 }])
        });
        for width in 3..=10 {
            for height in 2..=6 {
                let padded = pad_sprite_image(src.clone(), width, height);
                let (handle, mask) = frame_material(src.clone(), width, height, &mut images, &mut materials, false);
                let mat = &materials.get(&handle).unwrap().base;
                let image = images.get(mat.base_color_texture.as_ref().unwrap()).unwrap();
                assert!(
                    matches!(&image.sampler, bevy::image::ImageSampler::Descriptor(s) if s.mag_filter == bevy::image::ImageFilterMode::Nearest)
                );
                assert!(image.width() <= 5 && image.height() <= 3);
                assert_frame_pixels(&padded, image, mat.uv_transform);
                assert_eq!(mask.data, AlphaMask::from_image(&padded).data);
            }
        }
    }

    #[test]
    #[ignore = "requires installed MM6 monster sprites"]
    fn numbered_werewolf_roots_load_all_standing_frames() {
        let assets = DataAssets::new(openmm_data::get_data_path()).unwrap();
        let mut images = Assets::default();
        let mut materials = Assets::default();
        let mut cache = SpriteCache::default();
        for index in 168..=170 {
            let m = openmm_data::provider::monster::resolve_entry(index, assets.data(), &assets).unwrap();
            let (states, masks, w, h) = load_entity_sprites(
                &m.standing_sprite,
                &m.walking_sprite,
                &m.attacking_sprite,
                &m.dying_sprite,
                m.combat.monster_id,
                &assets,
                &mut images,
                &mut materials,
                &mut Some(&mut cache),
                m.variant,
                m.palette_id,
                false,
            );
            assert_eq!(states.first().map(Vec::len), Some(6), "{}", m.internal_name);
            assert_eq!(masks[0].len(), states[0].len());
            assert!(w > 0.0 && h > 0.0);
        }
    }

    #[test]
    #[ignore = "installed MM6 bat animations and palettes"]
    fn bat_animations_use_dsft_palettes() {
        let assets = DataAssets::new(openmm_data::get_data_path()).unwrap();
        let mut images = Assets::default();
        let mut materials = Assets::default();
        let mut cache = SpriteCache::default();
        for index in 6..=8 {
            let m = openmm_data::provider::monster::resolve_entry(index, assets.data(), &assets).unwrap();
            let desc = assets.data().monlist.get(index as usize).unwrap();
            let (states, masks, _, _) = load_entity_sprites(
                &m.standing_sprite,
                &m.walking_sprite,
                &m.attacking_sprite,
                &m.dying_sprite,
                u16::from(index) + 1,
                &assets,
                &mut images,
                &mut materials,
                &mut Some(&mut cache),
                m.variant,
                m.palette_id,
                false,
            );
            for (state, slot) in [0, 1, 2, 5, 4].into_iter().enumerate() {
                let mut frames = assets.data().dsft.group(&desc.sprite_names[slot]).to_vec();
                // The renderer holds the final death frame as the corpse.
                if slot == 5 {
                    frames.extend_from_slice(assets.data().dsft.group(&desc.sprite_names[6]));
                }
                assert_eq!(states[state].len(), frames.len());
                for (i, frame) in frames.iter().enumerate() {
                    let name = frame.sprite_name().unwrap();
                    for (dir, handle) in states[state][i].iter().enumerate() {
                        let key = if frame.is_image1() {
                            name.clone()
                        } else {
                            format!("{name}{dir}")
                        };
                        let expected = assets
                            .lod()
                            .sprite_with_palette(&key, frame.palette_id as u16)
                            .unwrap()
                            .into_rgba8();
                        let mat = &materials.get(handle).unwrap().base;
                        let image = images.get(mat.base_color_texture.as_ref().unwrap()).unwrap();
                        let mask = &masks[state][i][dir];
                        assert_frame_pixels(
                            &pad_sprite_image(expected, mask.width, mask.height),
                            image,
                            mat.uv_transform,
                        );
                    }
                }
            }
        }
    }

    #[test]
    #[ignore = "installed MM6 monster sprites and palettes"]
    fn native_pack_sprites_have_five_directions_and_distinct_tiers() {
        let assets = DataAssets::new(openmm_data::get_data_path()).unwrap();
        let mut images = Assets::default();
        let mut materials = Assets::default();
        let mut cache = SpriteCache::default();
        for first in [30, 51, 75] {
            let mut colors = std::collections::HashSet::new();
            for index in first..first + 3 {
                let m = openmm_data::provider::monster::resolve_entry(index, assets.data(), &assets).unwrap();
                let (frames, _, w, h) = load_sprite_frames(
                    &m.standing_sprite,
                    &assets,
                    &mut images,
                    &mut materials,
                    &mut Some(&mut cache),
                    m.variant,
                    0,
                    0,
                    m.palette_id,
                    false,
                );
                assert!(!frames.is_empty(), "{}", m.internal_name);
                for (dir, handle) in frames[0].iter().enumerate() {
                    let texture = materials.get(handle).unwrap().base.base_color_texture.as_ref().unwrap();
                    let image = images.get(texture).unwrap();
                    let pixels = image.data.as_ref().unwrap();
                    let expected = assets
                        .lod()
                        .sprite_with_palette(
                            &format!("{}{}{}", m.standing_sprite, if first == 51 { "" } else { "a" }, dir),
                            m.palette_id,
                        )
                        .unwrap()
                        .into_rgba8();
                    let expected = pad_sprite_image(expected, w as u32, h as u32);
                    assert_frame_pixels(&expected, image, materials.get(handle).unwrap().base.uv_transform);
                    if dir == 0 {
                        assert!(colors.insert(pixels.clone()));
                    }
                }
            }
        }
    }

    #[test]
    #[ignore = "uses the installed MM6 DSFT, sprites and Hive monster descriptors"]
    fn hive_reactor_keeps_numbered_frames_and_holds_after_preload() {
        let assets = DataAssets::new(openmm_data::get_data_path()).unwrap();
        let reactor = openmm_data::provider::monster::resolve_entry(172, assets.data(), &assets).unwrap();
        let mut images = Assets::default();
        let mut materials = Assets::default();
        let mut cache = SpriteCache::default();
        let mut first = None;
        for _ in 0..2 {
            let (states, masks, width, height) = load_entity_sprites(
                &reactor.standing_sprite,
                &reactor.walking_sprite,
                &reactor.attacking_sprite,
                &reactor.dying_sprite,
                reactor.combat.monster_id,
                &assets,
                &mut images,
                &mut materials,
                &mut Some(&mut cache),
                reactor.variant,
                reactor.palette_id,
                false,
            );
            assert!(width > 0. && height > 0.);
            // The attack holds ReaAT06 for four consecutive DSFT entries.
            assert_eq!(states[..4].iter().map(Vec::len).collect::<Vec<_>>(), [6, 6, 15, 7]);
            assert_eq!(masks[..4].iter().map(Vec::len).collect::<Vec<_>>(), [6, 6, 15, 7]);
            for frame in states.iter().flatten() {
                assert!(frame.iter().all(|m| m == &frame[0] && materials.contains(m)));
            }
            if let Some(ref cached) = first {
                assert_eq!(cached, &states);
            } else {
                first = Some(states);
            }
        }
    }

    fn make_mask(width: u32, height: u32, opaque: &[(u32, u32)]) -> AlphaMask {
        let mut data = vec![false; (width * height) as usize];
        for &(x, y) in opaque {
            data[(y * width + x) as usize] = true;
        }
        AlphaMask { width, height, data }
    }

    #[test]
    fn alpha_mask_opaque_pixel() {
        let mask = make_mask(4, 4, &[(1, 1), (2, 2)]);
        assert!(mask.test(1.5 / 4.0, 1.5 / 4.0));
    }

    #[test]
    fn alpha_mask_transparent_pixel() {
        let mask = make_mask(4, 4, &[(1, 1)]);
        assert!(!mask.test(0.5 / 4.0, 0.5 / 4.0)); // pixel (0,0) is transparent
    }

    #[test]
    fn alpha_mask_clamped_edges() {
        let mask = make_mask(2, 2, &[(0, 0), (1, 0), (0, 1), (1, 1)]);
        assert!(mask.test(-0.5, -0.5)); // clamps to (0,0)
        assert!(mask.test(1.5, 1.5)); // clamps to (1,1)
    }

    #[test]
    fn padded_sprite_keeps_rows_feet_and_alpha_cutoff() {
        let src = image::RgbaImage::from_fn(2, 2, |x, y| image::Rgba([1, x as u8, y as u8, 127 + x as u8]));
        let padded = pad_sprite_image(src.clone(), 5, 3);
        for (x, y, pixel) in padded.enumerate_pixels() {
            if (1..3).contains(&x) && y > 0 {
                assert_eq!(pixel, src.get_pixel(x - 1, y - 1));
            } else {
                assert_eq!(pixel.0, [0; 4]);
            }
        }
        let mask = AlphaMask::from_image(&padded);
        for (i, &opaque) in mask.data.iter().enumerate() {
            assert_eq!(opaque, i == 7 || i == 12);
        }
    }

    #[test]
    fn alpha_mask_from_image() {
        let mut img = image::RgbaImage::new(2, 2);
        img.put_pixel(0, 0, image::Rgba([255, 0, 0, 255])); // opaque
        img.put_pixel(1, 0, image::Rgba([0, 0, 0, 0])); // transparent
        img.put_pixel(0, 1, image::Rgba([0, 0, 0, 0])); // transparent
        img.put_pixel(1, 1, image::Rgba([0, 255, 0, 128])); // semi → opaque (>127)
        let mask = AlphaMask::from_image(&img);
        assert!(mask.test(0.25, 0.25)); // pixel (0,0) opaque
        assert!(!mask.test(0.75, 0.25)); // pixel (1,0) transparent
        assert!(mask.test(0.75, 0.75)); // pixel (1,1) semi-opaque → opaque
    }
}

pub(super) fn resize_actors(
    clock: Res<crate::mm6::game::state::GameTime>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut actors: Query<(&Actor, &Mesh3d, &mut SpriteSheet)>,
) {
    for (actor, handle, mut sheet) in &mut actors {
        let divisor = actor.effects.shrink(clock.ticks());
        if divisor != sheet.shrink_divisor
            && let Some(mut mesh) = meshes.get_mut(&handle.0)
        {
            sheet.resize_actor(&mut mesh, divisor);
        }
    }
}

#[test]
fn shrinking_keeps_feet_and_pick_bounds_aligned_then_restores_the_quad() {
    let mut sheet = SpriteSheet::new(vec![], vec![(96., 144.)], vec![]);
    let mut mesh = Mesh::from(Rectangle::new(96., 144.));
    let at = Vec3::new(10., 92., -1.);
    for divisor in [2, 3, 4, 1] {
        sheet.resize_actor(&mut mesh, divisor);
        let (center, w, h) = sheet.display_bounds(at).unwrap();
        assert_eq!(center.y - h * 0.5, 20.);
        assert!((h - 144. / f32::from(divisor)).abs() < 0.01);
        let Some(bevy::mesh::VertexAttributeValues::Float32x3(vertices)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION)
        else {
            panic!()
        };
        for &[x, y, _] in vertices {
            assert_eq!(x.abs(), w / 2.);
            assert_eq!((at.y + y - center.y).abs(), h / 2.);
        }
    }
    assert_eq!(sheet.display_bounds(at), Some((at, 96., 144.)));
}
