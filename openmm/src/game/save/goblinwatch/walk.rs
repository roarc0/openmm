//! Replay recorded waypoints through player input. Only steering is scripted.
use super::*;
use crate::game::{
    interaction::clickable::FaceInfo,
    map::{
        collision::{BuildingColliders, TerrainHeightMap, WaterMap, build_outdoor_colliders, probe_ground_height},
        coords::mm6_fixed_normal_to_bevy,
    },
    player::{Player, PlayerKeyBindings, PlayerPhysics, SpeedMultiplier, walk_schedule},
};
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};
use openmm_data::{dtile::Dtile, odm::Odm};

pub(super) struct Walker {
    player: Entity,
    window: Entity,
    tick: Schedule,
}

impl Walker {
    pub(super) fn new(w: &mut World, eye: Vec3) -> Self {
        assert!(w.contains_resource::<BuildingColliders>());
        w.resource_mut::<UiState>().mode = UiMode::World;
        assert!(!w.resource::<WorldState>().player.fly_mode);
        w.init_resource::<PlayerKeyBindings>();
        w.init_resource::<SpeedMultiplier>();
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::ArrowUp);
        if w.resource::<WorldState>().player.is_running {
            keys.press(KeyCode::ShiftLeft);
        }
        w.insert_resource(keys);
        let window = w
            .spawn((
                PrimaryWindow,
                CursorOptions {
                    grab_mode: CursorGrabMode::Locked,
                    ..default()
                },
            ))
            .id();
        let player = w
            .spawn((Player, Transform::from_translation(eye), PlayerPhysics::default()))
            .id();
        Self {
            player,
            window,
            tick: walk_schedule(),
        }
    }

    pub(super) fn advance(&mut self, w: &mut World) {
        self.tick.run(w);
        w.resource_mut::<ButtonInput<KeyCode>>().clear();
    }

    pub(super) fn towards(&mut self, w: &mut World, destination: Vec2) -> Vec3 {
        for _ in 0..1800 {
            let eye = w.get::<Transform>(self.player).unwrap().translation;
            let delta = destination - eye.xz();
            if delta.length() <= 12. {
                return eye;
            }
            w.get_mut::<Transform>(self.player)
                .unwrap()
                .look_to(Vec3::new(delta.x, 0., delta.y), Vec3::Y);
            w.resource_mut::<Time>()
                .advance_by(std::time::Duration::from_secs_f64(1. / 60.));
            self.advance(w);
            let after = w.resource::<WorldState>().player.position;
            assert!(
                eye.xz().distance(after.xz()) <= 24.,
                "unexpected step {eye:?} -> {after:?}"
            );
        }
        panic!(
            "blocked walking to {destination:?} at {:?}",
            w.resource::<WorldState>().player.position
        );
    }

    pub(super) fn finish(self, w: &mut World) -> Vec3 {
        let eye = w.get::<Transform>(self.player).unwrap().translation;
        w.despawn(self.player);
        w.despawn(self.window);
        w.resource_mut::<ButtonInput<KeyCode>>().reset_all();
        eye
    }
}

// Walk through the south gate, around the corner and onto the Town Hall steps.
// Reverse through the gate before climbing the gentler western ridge.
pub(super) const STREET: [Vec2; 3] = [
    Vec2::new(-9728., 7600.),
    Vec2::new(-10400., 7500.),
    Vec2::new(-10500., 6536.),
];
const START: Vec2 = Vec2::new(-9728., 11319.);
// D01 event 51 returns the party just outside the fort, facing north.
const EXIT: Vec2 = Vec2::new(-18400., 14982.);
const RIDGE: Vec2 = Vec2::new(-16800., 13000.);
const GATE: Vec2 = Vec2::new(-18432., 14900.);
pub(super) const HALL: Vec2 = Vec2::new(-11000., 6536.);

pub(super) fn to_town(w: &mut World) -> u16 {
    walk(w, START, STREET.into_iter().chain([HALL]), Vec3::NEG_X, 28)
}

pub(super) fn to_fort(w: &mut World) -> u16 {
    walk(
        w,
        HALL,
        STREET.into_iter().rev().chain([START, RIDGE, GATE]),
        Vec3::Z,
        101,
    )
}

pub(super) fn reenter(w: &mut World) -> u16 {
    walk(w, EXIT, [GATE].into_iter(), Vec3::Z, 101)
}

pub(super) fn return_to_hall(w: &mut World) -> u16 {
    walk(
        w,
        EXIT,
        [GATE, RIDGE, START].into_iter().chain(STREET).chain([HALL]),
        Vec3::NEG_X,
        28,
    )
}

pub(super) fn walk(w: &mut World, origin: Vec2, route: impl Iterator<Item = Vec2>, ray: Vec3, expected: u16) -> u16 {
    let assets = w.resource::<GameAssets>().assets();
    let map = Odm::load(assets, &w.resource::<CurrentMap>().0.filename()).unwrap();
    let tiles = Dtile::load(assets).unwrap();
    let walls = build_outdoor_colliders(&map.bsp_models);
    let pos = w.resource::<ActiveSave>().spawn_position;
    assert!(pos.xz().distance(origin) < 14., "unexpected departure point {pos:?}");
    let height = w.resource::<PlayerSettings>().eye_height;
    let ground = probe_ground_height(&map.height_map, Some(&walls), pos.x, pos.z);
    w.insert_resource(walls);
    w.insert_resource(TerrainHeightMap {
        heights: map.height_map.to_vec(),
    });
    w.insert_resource(WaterMap {
        cells: map
            .tile_map
            .iter()
            .map(|&tile| tiles.is_deep_water_tile(tile))
            .collect(),
    });
    let mut walker = Walker::new(w, Vec3::new(pos.x, ground + height, pos.z));
    for point in route {
        walker.towards(w, point);
    }
    let eye = walker.finish(w);
    w.remove_resource::<BuildingColliders>();
    w.remove_resource::<WaterMap>();
    w.remove_resource::<TerrainHeightMap>();
    let feet = Transform::from_translation(eye - Vec3::Y * height).looking_to(ray, Vec3::Y);
    w.resource_mut::<ActiveSave>().update_from_transform(&feet);
    // Include eventless walls so a door behind a building cannot win.
    let (_, id) = map
        .bsp_models
        .iter()
        .flat_map(|model| {
            model
                .faces
                .iter()
                .filter(|face| face.vertices_count >= 3 && !face.is_invisible())
                .map(move |face| {
                    let normal = Vec3::from(mm6_fixed_normal_to_bevy(face.plane.normal));
                    let vertices: Vec<_> = face.vertices_ids[..face.vertices_count as usize]
                        .iter()
                        .map(|&index| Vec3::from(model.vertices[index as usize]))
                        .collect();
                    FaceInfo {
                        event_id: face.cog_trigger_id,
                        normal,
                        plane_dist: normal.dot(vertices[0]),
                        vertices,
                    }
                })
        })
        .filter_map(|face| face.hit_distance(eye, ray, f32::INFINITY).map(|d| (d, face.event_id)))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap_or_else(|| panic!("no door in reach from {eye:?}"));
    assert_eq!(id, expected, "wrong door at {eye:?}");
    id
}
