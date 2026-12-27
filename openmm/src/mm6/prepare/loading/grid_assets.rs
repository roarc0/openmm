//! Decode into private asset stores. Never expose their indices to the renderer.
use super::*;
use crate::mm6::game::{
    spawn::decoration,
    sprites::{loading as sprites, material::SpriteMaterial},
};
use crate::shared::model_textures::ModelTextures;
use crate::shared::{terrain_mips, textures, water};
use std::collections::HashMap;

pub(crate) struct Textures {
    pub mips: Option<Image>,
    models: Vec<(String, (Image, Image))>,
    pub uploaded: ModelTextures,
}

impl Textures {
    pub(super) fn build(p: &mut LoadingProgress, cfg: &GameConfig) -> Self {
        let mips = p.terrain_texture.as_ref().map(terrain_mips::build);
        if cfg.reflective_water
            && let Some(mask) = &mut p.water_mask
        {
            use openmm_data::image::{ATLAS_TILE_PAD, ATLAS_TILE_SIZE};
            let width = mask.width() as usize;
            if let Some(data) = &mut mask.data {
                water::feather_shore(data, width, (ATLAS_TILE_SIZE + 2 * ATLAS_TILE_PAD) as usize);
            }
        }
        let mut models = HashMap::new();
        for sub in p.models.iter().flatten().flat_map(|m| &m.sub_meshes) {
            if let Some(tex) = &sub.texture {
                models.entry(sub.texture_name.to_ascii_lowercase()).or_insert_with(|| {
                    let mut image = tex.as_ref().clone();
                    image.sampler = crate::mm6::assets::sampler_for_filtering(&cfg.models_filtering);
                    (image.clone(), textures::filtered_image(image))
                });
            }
        }
        Self {
            mips,
            models: models.into_iter().collect(),
            uploaded: ModelTextures::new(cfg),
        }
    }

    // Each bitmap has a native and a filtered version. Spread background
    // uploads across frames instead of sending a whole town with its meshes.
    pub(crate) fn upload(&mut self, images: &mut Assets<Image>, cfg: &GameConfig, limit: usize) -> bool {
        for _ in 0..limit {
            let Some((name, (native, filtered))) = self.models.pop() else {
                break;
            };
            self.uploaded.warm(images, cfg, name, native, filtered);
        }
        self.models.is_empty()
    }
}

#[derive(Default)]
pub(super) struct Sprites {
    remaining: Vec<AssetId<SpriteMaterial>>,
    handles: HashMap<AssetId<SpriteMaterial>, Handle<SpriteMaterial>>,
    images: Assets<Image>,
    materials: Assets<SpriteMaterial>,
    cache: sprites::SpriteCache,
    statics: decoration::DecSpriteCache,
    meshes: Assets<Mesh>,
}

impl Sprites {
    pub(super) fn decode(p: &LoadingProgress, assets: &GameAssets, resident: sprites::ResidentGroups) -> Self {
        let mut s = Self::default();
        s.cache.resident = resident;
        // Preload the padded sizes selected by spawn_actor, including extra
        // animation states, rather than decoding unpadded groups twice.
        let mut actor = |standing: &str, walking: &str, attacking: &str, dying: &str, id, variant, palette| {
            s.cache.scale(assets.assets(), standing);
            sprites::load_entity_sprites(
                standing,
                walking,
                attacking,
                dying,
                id,
                assets.assets(),
                &mut s.images,
                &mut s.materials,
                &mut Some(&mut s.cache),
                variant,
                palette,
                false,
            );
        };
        if let Some(actors) = &p.resolved_actors {
            for a in actors.get_actors() {
                actor(
                    &a.standing_sprite,
                    &a.walking_sprite,
                    &a.attacking_sprite,
                    &a.dying_sprite,
                    a.combat.monster_id,
                    a.variant,
                    a.palette_id,
                );
            }
        }
        if let Some(monsters) = &p.resolved_monsters {
            for a in monsters.entries() {
                actor(
                    &a.standing_sprite,
                    &a.walking_sprite,
                    &a.attacking_sprite,
                    &a.dying_sprite,
                    a.combat.monster_id,
                    a.variant,
                    a.palette_id,
                );
            }
        }
        let lod = assets.lod();
        if let Some(decs) = &p.decorations {
            for dec in decs.entries() {
                let key = &dec.sprite_name;
                if dec.is_directional {
                    sprites::load_decoration_directions(
                        key,
                        assets.assets(),
                        &mut s.images,
                        &mut s.materials,
                        &mut Some(&mut s.cache),
                        dec.light_radius > 0,
                    );
                } else if dec.num_frames > 1 {
                    decoration::animation(dec, assets, &mut s.cache, &mut s.images, &mut s.materials);
                } else if !s.statics.contains_key(key)
                    && let Some(sprite) = lod.billboard(key, dec.declist_id)
                {
                    let (w, h) = sprite.dimensions();
                    let (m, mask) = sprites::sprite_to_material_with_mask(
                        sprite.image.to_rgba8(),
                        &mut s.images,
                        &mut s.materials,
                        false,
                    );
                    s.statics
                        .insert(key.clone(), (m, s.meshes.add(Rectangle::new(w, h)), w, h, mask));
                }
            }
        }
        s.cache.resident = default();
        s.remaining = s.materials.ids().collect();
        s
    }

    // A worker's handles can have the same indices as live assets. Keep reused
    // groups separate until every worker-local handle has been translated.
    pub(super) fn reuse(&mut self, shared: &sprites::ResidentGroups) {
        let mut skip = std::collections::HashSet::new();
        self.cache.groups.retain(|key, (frames, ..)| {
            let Some(group) = shared.get(key) else { return true };
            skip.extend(frames.iter().flatten().map(Handle::id));
            self.cache.reused.insert(key.clone(), (**group).clone());
            false
        });
        self.remaining.retain(|id| !skip.contains(id));
    }

    pub(super) fn upload(
        &mut self,
        images: &mut Assets<Image>,
        materials: &mut Assets<SpriteMaterial>,
        limit: usize,
    ) -> bool {
        for _ in 0..limit {
            let Some(id) = self.remaining.pop() else {
                break;
            };
            let mut mat = self.materials.remove(id).unwrap();
            let tex = mat.base.base_color_texture.as_mut().unwrap();
            *tex = images.add(self.images.remove(tex.id()).unwrap());
            self.handles.insert(id, materials.add(mat));
        }
        self.remaining.is_empty()
    }

    pub(super) fn publish(
        mut self,
        p: &mut LoadingProgress,
        meshes: &mut Assets<Mesh>,
        shared: &mut sprites::ResidentGroups,
    ) {
        let mut remap = |h: &mut Handle<SpriteMaterial>| {
            if *h != Handle::default() {
                *h = self.handles[&h.id()].clone();
            }
        };
        self.cache.remap_materials(&mut remap);
        for (mat, mesh, ..) in self.statics.values_mut() {
            remap(mat);
            *mesh = meshes.add(self.meshes.remove(mesh.id()).unwrap());
        }
        shared.extend(
            self.cache
                .groups
                .iter()
                .map(|(key, group)| (key.clone(), Arc::new(group.clone()))),
        );
        self.cache.groups.extend(std::mem::take(&mut self.cache.reused));
        p.sprite_cache = Some(self.cache);
        p.dec_sprite_cache = Some(self.statics);
    }
}

#[test]
fn shared_groups_preserve_live_handles_and_distinct_lighting() {
    fn worker(lights: &[bool]) -> Sprites {
        let mut s = Sprites::default();
        for &lit in lights {
            let (material, mask) = sprites::sprite_to_material_with_mask(
                image::RgbaImage::new(1, 1),
                &mut s.images,
                &mut s.materials,
                lit,
            );
            s.cache.groups.insert(
                ("actor".into(), lit),
                (
                    vec![std::array::from_fn(|_| material.clone())],
                    vec![std::array::from_fn(|_| mask.clone())],
                    1.,
                    1.,
                ),
            );
        }
        s.remaining = s.materials.ids().collect();
        s
    }
    let mut shared = sprites::ResidentGroups::default();
    let mut images = Assets::default();
    let mut materials = Assets::default();
    let mut meshes = Assets::default();
    let mut progress = LoadingProgress::default();
    let mut first = worker(&[false]);
    assert!(first.upload(&mut images, &mut materials, 1));
    first.publish(&mut progress, &mut meshes, &mut shared);
    let key = ("actor".into(), false);
    let original = shared[&key].0[0][0].clone();
    let mut next = worker(&[false, true]);
    next.reuse(&shared);
    assert!(next.upload(&mut images, &mut materials, 1));
    next.publish(&mut progress, &mut meshes, &mut shared);
    let groups = progress.sprite_cache.unwrap().groups;
    assert_eq!(groups[&key].0[0][0], original);
    assert_ne!(groups[&("actor".into(), true)].0[0][0], original);
    assert_eq!((images.len(), materials.len()), (2, 2));
}

#[test]
fn background_model_upload_respects_pair_budget() {
    let cfg = GameConfig::default();
    let mut textures = Textures {
        mips: None,
        models: (0..3)
            .map(|i| (i.to_string(), (Image::default(), Image::default())))
            .collect(),
        uploaded: ModelTextures::new(&cfg),
    };
    let mut images = Assets::default();
    assert!(!textures.upload(&mut images, &cfg, 2));
    assert_eq!(images.len(), 4);
    assert!(textures.upload(&mut images, &cfg, 2));
    assert_eq!(images.len(), 6);
    assert!(textures.upload(&mut images, &cfg, usize::MAX));
    assert_eq!(images.len(), 6);
}

#[test]
#[ignore = "requires installed MM6 sprites"]
fn worker_uses_resident_frames_before_decoding() {
    let assets = openmm_data::Assets::new(openmm_data::get_data_path()).unwrap();
    let m = openmm_data::provider::monster::resolve_entry(30, assets.data(), &assets).unwrap();
    let load = |s: &mut Sprites, lit| {
        sprites::load_sprite_frames(
            &m.standing_sprite,
            &assets,
            &mut s.images,
            &mut s.materials,
            &mut Some(&mut s.cache),
            m.variant,
            0,
            0,
            m.palette_id,
            lit,
        )
    };
    let mut first = Sprites::default();
    let original = load(&mut first, false);
    assert!(!original.0.is_empty());
    let mut worker = Sprites::default();
    worker.cache.resident = first
        .cache
        .groups
        .into_iter()
        .map(|(key, group)| (key, Arc::new(group)))
        .collect();
    for _ in 0..2 {
        let frames = load(&mut worker, false);
        assert_eq!(frames.0, original.0);
        assert!(Arc::ptr_eq(&frames.1[0][0], &original.1[0][0]));
        assert!(worker.images.is_empty() && worker.materials.is_empty());
    }
    load(&mut worker, true);
    assert!(!worker.images.is_empty());
    assert_eq!(worker.cache.reused.len(), 1);
}
