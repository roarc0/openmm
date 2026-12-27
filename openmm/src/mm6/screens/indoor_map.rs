//! One projection for the BLV outlines, journal arrow, HUD scroll and Wizard Eye.
use crate::mm6::{
    game::{map::indoor::OccluderFaces, player::PlayerCamera, state::WorldState},
    prepare::prepared::MapEdge,
};
use bevy::prelude::*;
use openmm_data::{save::exploration::IndoorExploration, utils::MapName};

use super::ui_assets::{hud_sampler, load_map_overview};
use crate::mm6::{assets::GameAssets, prepare::loading::PreparedIndoorWorld, system::config::GameConfig};

#[test]
fn north_is_up_and_off_center_dungeons_keep_their_aspect() {
    let edge = [Vec2::new(200., -600.), Vec2::new(600., -400.)];
    let view = Projection::fit(&[edge]).unwrap();
    assert_eq!(view.locate(Vec3::new(400., 75., -500.)), Vec2::splat(0.5));
    let delta = view.project(edge[1]) - view.project(edge[0]);
    assert!(delta.x > 0.9 && delta.x < 1.);
    assert!((delta.x - 2. * delta.y).abs() < 0.001);
    assert_eq!(Projection::default().locate(Vec3::ZERO), Vec2::splat(0.5));
    assert!(Projection::fit(&[]).is_none());
}

#[test]
#[ignore = "requires installed MM6"]
fn installed_outlines_align_with_their_world_vertices() {
    let assets = openmm_data::Assets::new(openmm_data::get_data_path()).unwrap();
    let files = assets.files_in("games").unwrap();
    let mut checked = 0;
    for file in files
        .iter()
        .map(String::as_str)
        .filter(|f| f.to_ascii_lowercase().ends_with(".blv"))
    {
        let blv = openmm_data::blv::Blv::load(&assets, file).unwrap_or_else(|err| panic!("{file}: {err}"));
        let edges: Vec<_> = crate::mm6::prepare::build_indoor::map_edges(&blv)
            .into_iter()
            .map(|edge| edge.points)
            .collect();
        let Some(view) = Projection::fit(&edges) else {
            assert!(blv.map_outlines.is_empty(), "{file}");
            continue;
        };
        checked += 1;
        let ink = image::Rgba([1, 2, 3, 255]);
        let canvas = view.render(&edges, 265, ink);
        let outline = blv
            .map_outlines
            .iter()
            .find(|line| {
                !blv.faces[line.face1_id as usize].is_invisible() && !blv.faces[line.face2_id as usize].is_invisible()
            })
            .unwrap();
        let first = &blv.vertices[outline.vertex1_id as usize];
        let point = view.locate(Vec3::from(crate::shared::coords::map_position(
            first.x.into(),
            first.y.into(),
            0,
        )));
        let pos = (point * 264.).round().as_uvec2();
        assert_eq!(*canvas.get_pixel(pos.x, pos.y), ink);
        assert!(canvas.pixels().filter(|p| **p == ink).count() > 10, "{file}");
        assert!(edges.iter().flatten().all(|v| {
            let p = view.project(*v);
            p.min_element() > 0. && p.max_element() < 1.
        }));
    }
    assert!(checked > 1);
    println!("Checked {checked} dungeon maps");
}

#[derive(Clone, Copy)]
pub(super) struct Projection {
    center: Vec2,
    span: f32,
}

impl Default for Projection {
    fn default() -> Self {
        Self {
            center: Vec2::ZERO,
            span: 128. * openmm_data::odm::ODM_TILE_SCALE,
        }
    }
}

impl Projection {
    fn fit(edges: &[[Vec2; 2]]) -> Option<Self> {
        let mut points = edges.iter().flatten().copied();
        let first = points.next()?;
        let (min, max) = points.fold((first, first), |(min, max), p| (min.min(p), max.max(p)));
        let width = (max - min).max_element();
        // Leave room for the seven-pixel MAPDIR arrow at both ends.
        (width > 0.).then_some(Self {
            center: (min + max) * 0.5,
            span: width * 1.06,
        })
    }

    fn project(self, point: Vec2) -> Vec2 {
        (point - self.center) / self.span + Vec2::splat(0.5)
    }

    pub(super) fn locate(self, point: Vec3) -> Vec2 {
        self.project(point.xz())
    }

    fn render(self, edges: &[[Vec2; 2]], size: u32, ink: image::Rgba<u8>) -> image::RgbaImage {
        let mut canvas = image::RgbaImage::new(size, size);
        self.paint(&mut canvas, edges.iter().copied(), ink);
        canvas
    }

    fn paint(self, canvas: &mut image::RgbaImage, edges: impl Iterator<Item = [Vec2; 2]>, ink: image::Rgba<u8>) {
        let size = canvas.width();
        for edge in edges {
            let [start, end] = edge.map(|v| self.project(v) * (size - 1) as f32);
            let steps = (end - start).abs().max_element().ceil().max(1.) as u32;
            for step in 0..=steps {
                let p = start.lerp(end, step as f32 / steps as f32).round().as_ivec2();
                if let Some(pixel) = canvas.get_pixel_mut_checked(p.x as u32, p.y as u32) {
                    *pixel = ink;
                }
            }
        }
    }
}

// MM6 0x492ACD / 0x493410 / 0x494FEB mark drawn faces. Our geometry
// is batched, so sample first hits through the player's camera instead.
// Shared occlusion includes the current positions of moving doors.
pub(super) fn discover(
    indoor: Option<Res<PreparedIndoorWorld>>,
    world: Option<ResMut<WorldState>>,
    occlusion: Option<ResMut<OccluderFaces>>,
    cameras: Query<(&Camera, &GlobalTransform), With<PlayerCamera>>,
    time: Res<Time<Real>>,
    mut next: Local<std::time::Duration>,
    mut visible: Local<std::collections::HashSet<usize>>,
) {
    let (Some(map), Some(mut world), Some(mut walls), Ok((camera, tf))) = (indoor, world, occlusion, cameras.single())
    else {
        return;
    };
    if !matches!(&world.map.name, MapName::Indoor(stem) if stem == &map.map_base)
        || (!map.is_added() && time.elapsed() < *next)
    {
        return;
    }
    *next = time.elapsed() + std::time::Duration::from_millis(100);
    visible.clear();
    sample_view(camera, tf, &mut walls, &map.occluder_faces, &mut visible);
    let key = world.map.name.filename();
    let mask = world.game_vars.indoor_exploration.entry(key).or_default();
    mark_seen(&map.map_edges, &visible, mask);
}

fn sample_view(
    camera: &Camera,
    tf: &GlobalTransform,
    walls: &mut OccluderFaces,
    faces: &[crate::mm6::prepare::loading::OccluderFaceData],
    visible: &mut std::collections::HashSet<usize>,
) {
    let Some(rect) = camera.logical_viewport_rect() else {
        return;
    };
    for y in 0..13 {
        for x in 0..17 {
            let uv = Vec2::new((x as f32 + 0.5) / 17., (y as f32 + 0.5) / 13.);
            if let Ok(ray) = camera.viewport_to_world(tf, rect.min + uv * rect.size())
                && let Some(index) = walls.visible_face(tf.translation(), *ray.direction, 10000.)
                && let Some(face) = faces.get(index)
            {
                visible.insert(face.face_id);
            }
        }
    }
}

// 0x43736B..0x4373AD (HUD), 0x437FF4..0x437FFE (book).
fn mark_seen(edges: &[MapEdge], visible: &std::collections::HashSet<usize>, mask: &mut IndoorExploration) {
    for edge in edges {
        if !mask.seen(edge.slot) && (edge.known || edge.faces.iter().any(|id| visible.contains(&usize::from(*id)))) {
            mask.reveal(edge.slot);
        }
    }
}

#[derive(Resource, Default)]
pub(super) struct MapCache {
    master: bool,
    name: Option<MapName>,
    outlines: Option<IndoorExploration>,
    pub(super) projection: Projection,
    pub(super) hud: Option<Handle<Image>>,
    pub(super) overview: Option<Handle<Image>>,
}

impl MapCache {
    pub(super) fn resolve(
        &mut self,
        master: bool,
        world: Option<&WorldState>,
        indoor: Option<&PreparedIndoorWorld>,
        game_assets: &GameAssets,
        images: &mut Assets<Image>,
        cfg: &GameConfig,
    ) {
        let name = world.map(|w| &w.map.name);
        let outlines = world
            .filter(|w| w.map.name.is_indoor())
            .and_then(|w| w.game_vars.indoor_exploration.get(&w.map.name.filename()));
        let master = master && matches!(name, Some(MapName::Indoor(_)));
        if self.master == master && self.name.as_ref() == name && self.outlines.as_ref() == outlines {
            return;
        }
        *self = Self::default();
        self.master = master;
        match name {
            Some(MapName::Outdoor(odm)) => {
                self.hud = load_map_overview(&odm.base_name(), game_assets, images, cfg);
                self.overview = self.hud.clone();
            }
            Some(MapName::Indoor(base)) => {
                let Some(map) = indoor.filter(|m| m.map_base == *base) else {
                    // Retry next frame if the new world's geometry isn't available yet.
                    return;
                };
                // Keep projection stable while revealing new corridors.
                let edges: Vec<_> = map.map_edges.iter().map(|edge| edge.points).collect();
                if let Some(view) = Projection::fit(&edges) {
                    let seen: Vec<_> = map
                        .map_edges
                        .iter()
                        .filter(|edge| edge.known || outlines.is_some_and(|mask| mask.seen(edge.slot)))
                        .map(|edge| edge.points)
                        .collect();
                    self.projection = view;
                    let mut draw = |size, color| {
                        let mut pixels = view.render(&seen, size, image::Rgba(color));
                        if master && size == 516 {
                            let edges = map
                                .clickable_faces
                                .iter()
                                .filter(|f| f.event_id != 0)
                                .flat_map(|f| polygon_edges(&f.vertices));
                            view.paint(&mut pixels, edges, image::Rgba([0, 255, 255, 255]));
                        }
                        let mut image = crate::mm6::assets::rgba8_to_bevy_image(pixels);
                        image.sampler = hud_sampler(cfg);
                        images.add(image)
                    };
                    // Transparent on the original book paper and MAPBACK, respectively.
                    self.overview = Some(draw(265, [67, 45, 28, 255]));
                    self.hud = Some(draw(516, [226, 218, 183, 255]));
                }
            }
            None => {}
        }
        self.outlines = outlines.cloned();
        self.name = name.cloned();
    }
}

#[test]
#[ignore = "requires installed MM6 Goblinwatch"]
fn goblinwatch_reveals_only_seen_outlines_and_retains_them_when_turning() {
    use crate::mm6::{
        game::map::{coords::mm6_to_bevy_yaw, indoor::OccluderFaceInfo},
        prepare::build_indoor,
    };
    use bevy::camera::{CameraProjection, RenderTargetInfo};
    use openmm_data::{blv::Blv, dlv::Dlv};

    let assets = openmm_data::Assets::new(openmm_data::get_data_path()).unwrap();
    let blv = Blv::load(&assets, "d01.blv").unwrap();
    let mut dlv = Dlv::new(&assets, "d01.blv", blv.door_count, blv.doors_data_size).unwrap();
    blv.initialize_doors(&mut dlv.doors);
    let faces = build_indoor::occluder_faces(&blv, &Blv::door_face_set(&dlv.doors, &blv.faces));
    let edges = build_indoor::map_edges(&blv);
    let mut walls = OccluderFaces::new(
        faces
            .iter()
            .map(|f| OccluderFaceInfo {
                normal: f.normal,
                plane_dist: f.plane_dist,
                vertices: f.vertices.clone(),
            })
            .collect(),
    );
    let mut camera = Camera::default();
    camera.computed.target_info = Some(RenderTargetInfo {
        physical_size: UVec2::new(460, 344),
        ..default()
    });
    camera.computed.clip_from_view = PerspectiveProjection {
        fov: 60f32.to_radians(),
        aspect_ratio: 460. / 344.,
        ..default()
    }
    .get_clip_from_view();
    let mut mask = IndoorExploration::default();
    let mut counts = vec![];
    // Entrance pose of the original re-save with a 16-step heading.
    for yaw in [1280, 256] {
        let tf = GlobalTransform::from(
            Transform::from_xyz(601., 177. + 100., -6871.).with_rotation(Quat::from_rotation_y(mm6_to_bevy_yaw(yaw))),
        );
        let mut visible = std::collections::HashSet::new();
        sample_view(&camera, &tf, &mut walls, &faces, &mut visible);
        mark_seen(&edges, &visible, &mut mask);
        counts.push(edges.iter().filter(|edge| mask.seen(edge.slot)).count());
    }
    println!("Outlines seen {counts:?} out of {}", edges.len());
    assert!(counts[0] > 0 && counts[0] < counts[1] && counts[1] < edges.len());
}

fn polygon_edges(vertices: &[Vec3]) -> impl Iterator<Item = [Vec2; 2]> + '_ {
    vertices
        .iter()
        .zip(vertices.iter().cycle().skip(1))
        .map(|(a, b)| [a.xz(), b.xz()])
}
#[test]
fn clickable_outline_closes_and_clips_at_map_border() {
    let points = [Vec3::ZERO, Vec3::X, Vec3::Z];
    let edges: Vec<_> = polygon_edges(&points).collect();
    assert_eq!(edges[2], [Vec2::Y, Vec2::ZERO]);
    let mut image = image::RgbaImage::new(8, 8);
    let ink = image::Rgba([0, 255, 255, 255]);
    Projection {
        span: 1.,
        center: Vec2::ZERO,
    }
    .paint(&mut image, edges.into_iter(), ink);
    assert_eq!(*image.get_pixel(4, 4), ink);
}
