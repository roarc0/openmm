//! Map-local bitmap sharing for BSP faces, dungeons, doors and EVT replacements.
use crate::shared::textures::filtered_image;
use crate::system::config::GameConfig;
use bevy::{platform::collections::HashMap, prelude::*};

#[derive(Resource, Default)]
pub(crate) struct ModelTextures {
    // Doors originally used the default repeat sampler, independent of models_filtering.
    images: HashMap<(String, bool), [Handle<Image>; 2]>,
    pub swaps: HashMap<String, Handle<StandardMaterial>>,
    enhanced: bool,
}

impl ModelTextures {
    pub fn new(cfg: &GameConfig) -> Self {
        Self {
            enhanced: cfg.dynamic_lighting(),
            ..default()
        }
    }

    pub(crate) fn warm(
        &mut self,
        images: &mut Assets<Image>,
        cfg: &GameConfig,
        name: String,
        mut native: Image,
        filtered: Image,
    ) {
        native.sampler = crate::shared::textures::sampler_for_filtering(&cfg.models_filtering);
        self.images
            .insert((name, false), [images.add(native), images.add(filtered)]);
    }

    pub fn get(
        &mut self,
        images: &mut Assets<Image>,
        name: &str,
        source: &Image,
        cfg: &GameConfig,
        door: bool,
    ) -> Handle<Image> {
        let pair = self.images.entry((name.to_ascii_lowercase(), door)).or_insert_with(|| {
            let mut native = source.clone();
            native.sampler = if door {
                crate::shared::textures::repeat_sampler()
            } else {
                crate::shared::textures::sampler_for_filtering(&cfg.models_filtering)
            };
            let filtered = filtered_image(native.clone());
            [images.add(native), images.add(filtered)]
        });
        pair[usize::from(self.enhanced)].clone()
    }
}

// Rebind only model images when lighting changes. Cached EVT materials are
// included even if a different material is currently attached to the face.
pub(crate) fn switch(
    cfg: Res<GameConfig>,
    mut textures: ResMut<ModelTextures>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let enhanced = cfg.dynamic_lighting();
    if textures.enhanced == enhanced {
        return;
    }
    textures.enhanced = enhanced;
    let index = usize::from(enhanced);
    let replacements: HashMap<_, _> = textures
        .images
        .values()
        .map(|pair| (pair[1 - index].id(), &pair[index]))
        .collect();
    let changes: Vec<_> = materials
        .iter()
        .filter_map(|(id, mat)| {
            let next = replacements.get(&mat.base_color_texture.as_ref()?.id())?;
            Some((id, (*next).clone()))
        })
        .collect();
    for (id, next) in changes {
        if let Some(mut mat) = materials.get_mut(id) {
            mat.base_color_texture = Some(next);
        }
    }
}

#[test]
fn repeated_faces_share_images_and_switch_back_to_the_native_handle() {
    let mut cfg = GameConfig {
        lighting: "classic".into(),
        ..default()
    };
    let mut textures = ModelTextures::new(&cfg);
    let mut images = Assets::default();
    let source = crate::shared::textures::rgba8_to_bevy_image(image::RgbaImage::new(4, 4));
    let native = textures.get(&mut images, "Wall", &source, &cfg, false);
    assert_eq!(native, textures.get(&mut images, "wall", &source, &cfg, false));
    assert_eq!(images.len(), 2);
    let mut materials = Assets::default();
    let handle = materials.add(StandardMaterial {
        base_color_texture: Some(native.clone()),
        ..default()
    });
    let mut app = App::new();
    cfg.lighting = "enhanced".into();
    app.insert_resource(cfg)
        .insert_resource(textures)
        .insert_resource(materials)
        .add_systems(Update, switch);
    app.update();
    let texture = |app: &App| {
        app.world()
            .resource::<Assets<StandardMaterial>>()
            .get(&handle)
            .unwrap()
            .base_color_texture
            .clone()
            .unwrap()
    };
    let filtered = texture(&app);
    assert_ne!(filtered, native);
    app.world_mut().resource_mut::<GameConfig>().lighting = "classic+".into();
    app.update();
    assert_eq!(texture(&app), filtered);
    app.world_mut().resource_mut::<GameConfig>().lighting = "classic".into();
    app.update();
    assert_eq!(texture(&app), native);
}
