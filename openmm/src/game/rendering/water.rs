//! Optional forward water pass. Keep opaque terrain in the depth buffer so
//! the shoreline and buildings can be traced without a second world camera.
use bevy::{prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef};

use super::sky::{SKY_PROJECTION, SkyMaterial};
use crate::game::map::collision::WaterMap;
use crate::game::map::outdoor::{BspWaterMaterial, TerrainMaterial};
use crate::system::config::GameConfig;
use openmm_data::odm::{ODM_SIZE, ODM_TILE_SCALE};

pub struct WaterPlugin;

impl Plugin for WaterPlugin {
    fn build(&self, app: &mut App) {
        if app.world().resource::<GameConfig>().reflective_water {
            app.add_plugins(MaterialPlugin::<ReflectiveWater>::default())
                .add_systems(PreUpdate, attach_water);
        }
    }
}

#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
struct ReflectiveWater {
    // Bevy binds white for None, covering the whole face of a pool or fountain.
    #[texture(0)]
    #[sampler(1)]
    mask: Option<Handle<Image>>,
    #[texture(2)]
    #[sampler(3)]
    sky: Handle<Image>,
    #[uniform(4)]
    sky_projection: Vec4,
    #[texture(5, dimension = "2d_array")]
    #[sampler(6)]
    bed: Option<Handle<Image>>,
    #[uniform(7)]
    bed_layer: i32,
    #[texture(8)]
    #[sampler(9)]
    depth: Option<Handle<Image>>,
    #[uniform(10)]
    map_span: f32,
}

impl Material for ReflectiveWater {
    fn fragment_shader() -> ShaderRef {
        "shaders/reflective_water.wesl".into()
    }

    fn reads_view_transmission_texture(&self) -> bool {
        true
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

type NewTerrain<'w, 's> = Query<
    'w,
    's,
    (Entity, &'static Mesh3d, &'static MeshMaterial3d<TerrainMaterial>),
    Added<MeshMaterial3d<TerrainMaterial>>,
>;

/// Estimate submersion from distance to land. Shore tiles count as land.
/// Four eight-neighbour passes reach the deep-water cutoff. Clamp at the
/// map edge so an ocean reaching the boundary stays deep.
fn depth_map(map: &WaterMap) -> Option<Image> {
    use bevy::{
        asset::RenderAssetUsages,
        image::ImageSampler,
        render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    };
    const N: usize = ODM_SIZE;
    if map.cells.len() != N * N {
        return None;
    }
    let mut field: Vec<u8> = map.cells.iter().map(|&water| if water { 255 } else { 0 }).collect();
    let mut next = field.clone();
    for _ in 0..4 {
        for (i, d) in next.iter_mut().enumerate() {
            if field[i] != 255 {
                *d = field[i];
                continue;
            }
            let (x, y) = (i % N, i / N);
            for row in y.saturating_sub(1)..=(y + 1).min(N - 1) {
                for col in x.saturating_sub(1)..=(x + 1).min(N - 1) {
                    let step = if row == y || col == x { 64 } else { 91 };
                    *d = (*d).min(field[row * N + col].saturating_add(step));
                }
            }
        }
        std::mem::swap(&mut field, &mut next);
    }
    let mut image = Image::new(
        Extent3d {
            width: N as u32,
            height: N as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        field,
        TextureFormat::R8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    Some(image)
}

fn attach_water(
    mut commands: Commands,
    terrain: NewTerrain,
    map: Option<Res<WaterMap>>,
    mut images: ResMut<Assets<Image>>,
    prepared: Option<Res<crate::prepare::loading::PreparedWorld>>,
    pools: Query<Entity, Added<MeshMaterial3d<BspWaterMaterial>>>,
    mut terrain_materials: ResMut<Assets<TerrainMaterial>>,
    sky: Query<&MeshMaterial3d<SkyMaterial>>,
    skies: Res<Assets<SkyMaterial>>,
    mut materials: ResMut<Assets<ReflectiveWater>>,
) {
    if terrain.is_empty() && pools.is_empty() {
        return;
    }
    let Some(sky) = sky.single().ok().and_then(|handle| skies.get(handle.id())) else {
        warn!("No active sky for reflections, keeping original water");
        return;
    };
    let water = ReflectiveWater {
        mask: None,
        bed: None,
        bed_layer: -1,
        depth: None,
        map_span: ODM_SIZE as f32 * ODM_TILE_SCALE,
        sky: sky.sky_texture.clone(),
        sky_projection: SKY_PROJECTION,
    };
    let depth = if terrain.is_empty() {
        None
    } else {
        map.as_deref().and_then(depth_map).map(|image| images.add(image))
    };
    for (entity, mesh, handle) in &terrain {
        let Some(mut mat) = terrain_materials.get_mut(handle.id()) else {
            continue;
        };
        mat.extension.reflective_overlay = 1;
        let surface = materials.add(ReflectiveWater {
            mask: Some(mat.extension.water_mask.clone()),
            depth: depth.clone(),
            bed: Some(mat.extension.terrain_mips.clone()),
            bed_layer: prepared
                .as_ref()
                .and_then(|p| p.water_bed_layer)
                .map_or(-1, |i| i as i32),
            ..water.clone()
        });
        // Share geometry with the land. Equal-depth fragments pass Bevy's
        // reverse-Z test, and the atlas mask discards every dry pixel.
        commands
            .entity(entity)
            .with_child((mesh.clone(), MeshMaterial3d(surface)));
    }
    if !pools.is_empty() {
        let surface = materials.add(water);
        for entity in &pools {
            commands
                .entity(entity)
                .remove::<MeshMaterial3d<BspWaterMaterial>>()
                .insert(MeshMaterial3d(surface.clone()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::map::outdoor::spawn_terrain::WaterExtension;

    #[test]
    fn estimated_depth_follows_the_coast_without_wrapping() {
        let mut map = WaterMap {
            cells: vec![true; ODM_SIZE * ODM_SIZE],
        };
        map.cells[0] = false;
        let pixels = depth_map(&map).unwrap().data.unwrap();
        assert_eq!(&pixels[..5], &[0, 64, 128, 192, 255]);
        assert_eq!(pixels[ODM_SIZE + 1], 91);
        assert_eq!(pixels[ODM_SIZE - 1], 255);
        assert_eq!(pixels[ODM_SIZE * (ODM_SIZE - 1)], 255);
    }

    #[test]
    fn reflective_water_shares_terrain_geometry_and_only_masks_land() {
        let mut app = App::new();
        app.init_resource::<Assets<Image>>()
            .init_resource::<Assets<TerrainMaterial>>()
            .init_resource::<Assets<ReflectiveWater>>()
            .init_resource::<Assets<SkyMaterial>>()
            .add_systems(Update, attach_water);
        let world = app.world_mut();
        let sky = world.resource_mut::<Assets<SkyMaterial>>().add(SkyMaterial {
            atmosphere: Vec4::Y,
            moon: Vec4::ZERO,
            sky_texture: default(),
        });
        world.spawn(MeshMaterial3d(sky));
        let mut images = Assets::<Image>::default();
        let mask = images.add(Image::default());
        let mat = world.resource_mut::<Assets<TerrainMaterial>>().add(TerrainMaterial {
            base: default(),
            extension: WaterExtension {
                terrain_mips: default(),
                water_mask: mask.clone(),
                reflective_overlay: 0,
                water_texture: default(),
            },
        });
        let terrain = world.spawn((Mesh3d::default(), MeshMaterial3d(mat))).id();
        let pool = world.spawn(MeshMaterial3d::<BspWaterMaterial>::default()).id();
        app.update();
        app.update();

        let world = app.world();
        let handle = world.get::<MeshMaterial3d<TerrainMaterial>>(terrain).unwrap();
        let base = world.resource::<Assets<TerrainMaterial>>().get(handle.id()).unwrap();
        assert_eq!(base.extension.reflective_overlay, 1);
        let children = world.get::<Children>(terrain).unwrap();
        assert_eq!(children.len(), 1);
        let surface = children[0];
        assert_eq!(
            world.get::<Mesh3d>(surface).unwrap().id(),
            world.get::<Mesh3d>(terrain).unwrap().id()
        );
        let water = |entity| {
            let handle = world.get::<MeshMaterial3d<ReflectiveWater>>(entity).unwrap();
            world.resource::<Assets<ReflectiveWater>>().get(handle.id()).unwrap()
        };
        assert_eq!(water(surface).mask.as_ref(), Some(&mask));
        assert_eq!(water(surface).bed.as_ref(), Some(&base.extension.terrain_mips));
        assert!(water(pool).bed.is_none());
        assert_eq!(water(pool).bed_layer, -1);
        assert!(water(pool).mask.is_none());
        assert!(world.get::<MeshMaterial3d<BspWaterMaterial>>(pool).is_none());
        assert_eq!(world.resource::<Assets<ReflectiveWater>>().len(), 2);
        assert!(water(surface).reads_view_transmission_texture());
    }
}
