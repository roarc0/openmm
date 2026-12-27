//! Decode into private asset stores. Never expose their indices to the renderer.
use super::*;
use crate::mm6::game::{
    map::{
        model_textures,
        outdoor::{spawn_terrain, terrain_mips},
    },
    spawn::decoration,
    sprites::{loading as sprites, material::SpriteMaterial},
};
use std::collections::HashMap;

pub(crate) struct Textures {
    pub mips: Option<Image>,
    pub models: HashMap<String, (Image, Image)>,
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
                spawn_terrain::feather_shore(data, width, (ATLAS_TILE_SIZE + 2 * ATLAS_TILE_PAD) as usize);
            }
        }
        let mut models = HashMap::new();
        for sub in p.models.iter().flatten().flat_map(|m| &m.sub_meshes) {
            if let Some(tex) = &sub.texture {
                models.entry(sub.texture_name.to_ascii_lowercase()).or_insert_with(|| {
                    let mut image = tex.clone();
                    image.sampler = crate::mm6::assets::sampler_for_filtering(&cfg.models_filtering);
                    (image.clone(), model_textures::filtered_image(image))
                });
            }
        }
        Self { mips, models }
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
    pub(super) fn decode(p: &LoadingProgress, assets: &GameAssets) -> Self {
        let mut s = Self::default();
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
        s.remaining = s.materials.ids().collect();
        s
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

    pub(super) fn publish(mut self, p: &mut LoadingProgress, meshes: &mut Assets<Mesh>) {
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
        p.sprite_cache = Some(self.cache);
        p.dec_sprite_cache = Some(self.statics);
    }
}
