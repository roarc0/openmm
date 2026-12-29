//! Render a separate cutout into the sun's shadow map. The player camera
//! never sees this layer. Parenting keeps visibility, movement and lifetime
//! tied to the source even when a whole outdoor map is parked.
use super::{
    FacingYaw, GameState,
    loading::{SpriteSheet, direction_for_angle},
    material::SpriteMaterial,
};
use crate::mm6::game::actors::Actor;
use bevy::{camera::visibility::RenderLayers, prelude::*};

pub(crate) const SUN_LAYER: usize = 1;

#[derive(Component)]
pub(crate) struct CastSpriteShadow;

#[derive(Component)]
struct SunCutout;

pub(super) fn register(app: &mut App) {
    app.add_systems(
        PostUpdate,
        (spawn, orient)
            .chain()
            .before(TransformSystems::Propagate)
            .run_if(in_state(GameState::Game)),
    );
}

fn spawn(
    mut commands: Commands,
    sources: Query<(Entity, &Mesh3d, &MeshMaterial3d<SpriteMaterial>), Added<CastSpriteShadow>>,
) {
    for (entity, mesh, material) in &sources {
        commands.spawn((
            ChildOf(entity),
            SunCutout,
            RenderLayers::layer(SUN_LAYER),
            mesh.clone(),
            material.clone(),
            Transform::default(),
        ));
    }
}

type ShadowSource<'a> = (
    &'a Transform,
    &'a MeshMaterial3d<SpriteMaterial>,
    Option<&'a SpriteSheet>,
    Option<&'a Actor>,
    Option<&'a FacingYaw>,
);

fn orient(
    sun: Query<(&Transform, &DirectionalLight), Without<SunCutout>>,
    sources: Query<ShadowSource, Without<SunCutout>>,
    mut cutouts: Query<(&ChildOf, &mut Transform, &mut MeshMaterial3d<SpriteMaterial>), With<SunCutout>>,
) {
    let Ok((light, settings)) = sun.single() else { return };
    if !settings.shadow_maps_enabled {
        return;
    }
    let toward = light.back();
    let yaw = toward.x.atan2(toward.z);
    let rotation = Quat::from_rotation_y(yaw);
    for (parent, mut local, mut material) in &mut cutouts {
        let Ok((source, visible, sheet, actor, facing)) = sources.get(parent.parent()) else {
            continue;
        };
        let frame = sheet.and_then(|s| s.states.get(s.current_state)?.get(s.current_frame));
        let (handle, mirrored) = if let Some(frame) = frame {
            let facing = actor
                .map(|a| a.facing_yaw)
                .or_else(|| facing.map(|f| f.0))
                .unwrap_or_default();
            let (index, mirrored) = direction_for_angle(facing, yaw);
            (&frame[index], mirrored)
        } else {
            (&visible.0, false)
        };
        if material.0 != *handle {
            material.0 = handle.clone();
        }
        local.set_if_neq(relative_pose(source, rotation, mirrored));
    }
}

// Billboard transforms contain yaw and an optional X reflection. Reflecting
// across X reverses the relative yaw as well as the texture handedness.
fn relative_pose(source: &Transform, rotation: Quat, mirrored: bool) -> Transform {
    let relative = source.rotation.inverse() * rotation;
    let flipped = source.scale.x < 0.;
    let mut pose = Transform::from_rotation(if flipped { relative.inverse() } else { relative });
    if flipped != mirrored {
        pose.scale.x = -1.;
    }
    pose
}

#[test]
fn camera_motion_and_mirroring_leave_shadow_in_world_space() {
    let sun = Quat::from_rotation_y(1.4);
    for angle in [0., 0.3, -1.5, 3.1] {
        for x in [-1., 1.] {
            let mut source = Transform::from_xyz(13., 7., -18.).with_rotation(Quat::from_rotation_y(angle));
            source.scale.x = x;
            for mirror in [true, false] {
                let pose = relative_pose(&source, sun, mirror);
                let world = source.to_matrix() * pose.to_matrix();
                let mut expected = Transform::from_translation(source.translation).with_rotation(sun);
                expected.scale.x = if mirror { -1. } else { 1. };
                assert!(world.abs_diff_eq(expected.to_matrix(), 1e-5));
            }
        }
    }
}

#[test]
fn sun_selects_animation_frame_independently_of_visible_material() {
    let mut app = App::new();
    app.add_systems(Update, (spawn, orient).chain());
    let materials = Assets::<SpriteMaterial>::default();
    let frames: Vec<[_; 5]> = (0..2)
        .map(|_| std::array::from_fn(|_| materials.reserve_handle()))
        .collect();
    let mut sheet = SpriteSheet::new(vec![frames.clone()], vec![], vec![]);
    sheet.current_frame = 1;
    let sprite = app
        .world_mut()
        .spawn((
            CastSpriteShadow,
            Mesh3d::default(),
            MeshMaterial3d(frames[1][0].clone()),
            sheet,
            FacingYaw(0.),
        ))
        .id();
    let sun = app
        .world_mut()
        .spawn((
            DirectionalLight {
                shadow_maps_enabled: true,
                ..default()
            },
            Transform::from_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
        ))
        .id();
    for (index, sign) in [(2, -1.), (0, 1.)] {
        app.update();
        let world = app.world_mut();
        let (tf, mat, layers) = world
            .query_filtered::<(&Transform, &MeshMaterial3d<SpriteMaterial>, &RenderLayers), With<SunCutout>>()
            .single(world)
            .unwrap();
        assert_eq!(tf.scale.x, sign);
        assert_eq!(mat.0, frames[1][index]);
        assert!(!layers.intersects(&RenderLayers::default()));
        assert_eq!(
            world.get::<MeshMaterial3d<SpriteMaterial>>(sprite).unwrap().0,
            frames[1][0]
        );
        world.get_mut::<Transform>(sun).unwrap().rotation = Quat::IDENTITY;
    }
}
