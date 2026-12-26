//! Held input publishes a snapshot each frame. Missing a frame dismisses the panel.
mod card;
use super::{REF_H, REF_W, fonts::GameFonts, runtime::ScreenLayers};
use crate::{
    assets::GameAssets,
    game::{
        actors::{Actor, damage::CombatProfile},
        interaction::{MonsterInteractable, facing_rotation, raycast::billboard_hit_test},
        map::indoor::OccluderFaces,
        player::PlayerCamera,
        sprites::loading::SpriteSheet,
        ui::{UiMode, UiState},
    },
    system::config::GameConfig,
};
use bevy::{
    prelude::*,
    window::{CursorGrabMode, CursorOptions, PrimaryWindow},
};
use openmm_data::save::inventory::equipment::InspectedItem;
#[derive(Clone, PartialEq)]
pub(super) enum Subject {
    Item(InspectedItem),
    Enemy {
        name: String,
        hp: i16,
        max: i16,
        kind: Option<u16>,
    },
}

#[derive(Message)]
pub(super) struct Inspect(pub Subject, pub Vec2);

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct InspectionView<'w, 's> {
    window: Query<'w, 's, (&'static Window, &'static CursorOptions), With<PrimaryWindow>>,
    camera: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<PlayerCamera>>,
    cfg: Res<'w, GameConfig>,
    ui_assets: Res<'w, super::ui_assets::UiAssets>,
    layers: Res<'w, ScreenLayers>,
    ui: Res<'w, UiState>,
}

pub(super) fn enemy(
    mouse: Res<ButtonInput<MouseButton>>,
    pads: Query<&Gamepad>,
    view: InspectionView,
    actors: Query<(&Actor, &GlobalTransform, &SpriteSheet, Option<&CombatProfile>), With<MonsterInteractable>>,
    mut walls: Option<ResMut<OccluderFaces>>,
    mut inspect: MessageWriter<Inspect>,
) {
    let stick = pads.iter().any(|pad| pad.pressed(GamepadButton::RightThumb));
    if !(stick || mouse.pressed(MouseButton::Right))
        || !matches!(
            (view.ui.mode, view.layers.top_modal_id()),
            (UiMode::World, None) | (UiMode::TurnBattle, Some("turnbattle"))
        )
    {
        return;
    }
    let (Ok((camera, tf)), Ok((window, cursor))) = (view.camera.single(), view.window.single()) else {
        return;
    };
    let origin = tf.translation();
    let (x, y, w, h) = crate::game::rendering::viewport::viewport_rect(window, &view.cfg, &view.ui_assets);
    let viewport = Rect::from_corners(Vec2::new(x, y), Vec2::new(x + w, y + h));
    let (dir, point) = if stick || cursor.grab_mode != CursorGrabMode::None {
        (*tf.forward(), viewport.center())
    } else {
        let Some(p) = window.cursor_position().filter(|p| viewport.contains(*p)) else {
            return;
        };
        // At reduced render scales the camera projects into an off-screen image.
        let Some(target) = camera.logical_viewport_rect() else {
            return;
        };
        let pixel = target.min + (p - viewport.min) / viewport.size() * target.size();
        let Ok(ray) = camera.viewport_to_world(tf, pixel) else {
            return;
        };
        (*ray.direction, p)
    };
    let anchor = point * Vec2::new(REF_W / window.width(), REF_H / window.height());
    let mut limit = walls
        .as_deref_mut()
        .map_or(view.cfg.draw_distance, |w| {
            w.min_hit_t_max(origin, dir, view.cfg.draw_distance)
        })
        .min(view.cfg.draw_distance);
    let mut nearest = None;
    for (actor, at, sprite, profile) in &actors {
        let center = at.translation();
        if actor.hp <= 0 || (center - origin).dot(dir) <= 0. {
            continue;
        }
        let Some(&(w, h)) = sprite.state_dimensions.get(sprite.current_state) else {
            continue;
        };
        if let Some(distance) = billboard_hit_test(
            origin,
            dir,
            center,
            facing_rotation(origin, *tf.forward(), center),
            w / 2.,
            h / 2.,
            sprite.current_mask.as_deref(),
        ) && distance < limit
        {
            limit = distance;
            nearest = Some((actor, profile));
        }
    }
    if let Some((actor, profile)) = nearest {
        inspect.write(Inspect(
            Subject::Enemy {
                name: actor.name.clone(),
                hp: actor.hp,
                max: actor.max_hp,
                kind: profile.map(|p| p.0.monster_id),
            },
            anchor,
        ));
    }
}

// Reuse the bitmap while the underlying item or monster stats stay unchanged.
pub(super) fn display(
    mut commands: Commands,
    mut requests: MessageReader<Inspect>,
    mut current: Local<Option<(Subject, Entity, Vec2)>>,
    assets: Res<GameAssets>,
    fonts: Res<GameFonts>,
    mut images: ResMut<Assets<Image>>,
    console: Option<Res<super::debug::console::ConsoleState>>,
) {
    let request = requests
        .read()
        .last()
        .filter(|_| !console.as_ref().is_some_and(|c| c.open));
    if current
        .as_ref()
        .is_some_and(|(key, _, _)| request.is_none_or(|r| r.0 != *key))
        && let Some((_, id, _)) = current.take()
    {
        commands.entity(id).try_despawn();
    }
    let Some(Inspect(subject, point)) = request else { return };
    if current.is_none() {
        let Some(bitmap) = subject.card(&assets).and_then(|c| c.paint(&assets, &fonts)) else {
            return;
        };
        let mut image = crate::assets::rgba8_to_bevy_image(bitmap);
        image.sampler = bevy::image::ImageSampler::nearest();
        let size = image.size_f32();
        let id = commands
            .spawn((
                ImageNode::new(images.add(image)),
                GlobalZIndex(1100),
                bevy::ui::FocusPolicy::Pass,
            ))
            .id();
        *current = Some((subject.clone(), id, size));
    }
    let (_, id, size) = current.as_ref().unwrap();
    let x = if point.x > REF_W / 2. {
        point.x - size.x - 12.
    } else {
        point.x + 12.
    };
    let y = (point.y - size.y / 2.).clamp(4., (REF_H - size.y - 4.).max(4.));
    commands.entity(*id).insert(Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(x / REF_W * 100.),
        top: Val::Percent(y / REF_H * 100.),
        width: Val::Percent(size.x / REF_W * 100.),
        height: Val::Percent(size.y.min(REF_H - 8.) / REF_H * 100.),
        ..default()
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "installed bitmap fonts and monster data"]
    fn inspection_panel_reuses_unchanged_art_and_dismisses_on_release() {
        let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
        let mut app = App::new();
        app.insert_resource(GameFonts::load(&assets))
            .insert_resource(assets)
            .init_resource::<Assets<Image>>()
            .add_message::<Inspect>()
            .add_systems(PostUpdate, display);
        let frame = |app: &mut App, hp: Option<i16>| {
            if let Some(hp) = hp {
                app.world_mut().write_message(Inspect(
                    Subject::Enemy {
                        name: "Goblin".into(),
                        hp,
                        max: 10,
                        kind: None,
                    },
                    Vec2::new(638., 478.),
                ));
            }
            app.update();
            let world = app.world_mut();
            let mut query = world.query::<(&ImageNode, &Node)>();
            let (image, node) = query.single(world).ok()?;
            assert!(matches!(node.left, Val::Percent(x) if (0.0..55.).contains(&x)));
            Some(image.image.id())
        };
        let first = frame(&mut app, Some(10)).unwrap();
        assert_eq!(frame(&mut app, Some(10)), Some(first));
        assert_ne!(frame(&mut app, Some(3)).unwrap(), first);
        assert!(frame(&mut app, None).is_none());
    }

    #[test]
    fn inspection_picks_the_nearest_live_enemy_until_release_or_occlusion() {
        use crate::game::{
            actors::{ActorParams, MonsterAiType},
            map::indoor::OccluderFaceInfo,
        };
        let mut app = App::new();
        app.init_resource::<GameConfig>()
            .init_resource::<super::super::ui_assets::UiAssets>()
            .init_resource::<ScreenLayers>()
            .init_resource::<UiState>()
            .init_resource::<ButtonInput<MouseButton>>()
            .add_message::<Inspect>()
            .add_systems(Update, enemy);
        let world = app.world_mut();
        world.spawn((
            Window::default(),
            PrimaryWindow,
            CursorOptions {
                grab_mode: CursorGrabMode::Confined,
                ..default()
            },
        ));
        world.spawn((Camera::default(), PlayerCamera, GlobalTransform::IDENTITY));
        for (z, hp) in [(-1200., 20), (-900., 9), (-200., 0)] {
            let position = Vec3::new(0., 0., z);
            world.spawn((
                Actor::new(ActorParams {
                    name: "Goblin".into(),
                    hp,
                    move_speed: 0.,
                    position,
                    hostile: true,
                    sound_ids: [0; 4],
                    tether_distance: 0.,
                    attack_range: 0.,
                    ddm_id: -1,
                    group_id: 0,
                    aggro_range: 0.,
                    recovery_secs: 1.,
                    sprite_half_height: 30.,
                    collision_radius: 10.,
                    can_fly: false,
                    ai_type: MonsterAiType::Normal,
                }),
                GlobalTransform::from_translation(position),
                MonsterInteractable { name: "Goblin".into() },
                SpriteSheet::new(vec![], vec![(40., 60.)], vec![]),
            ));
        }
        let pick = |app: &mut App| {
            app.update();
            app.world_mut()
                .resource_mut::<Messages<Inspect>>()
                .drain()
                .next()
                .map(|message| message.0)
        };
        world
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Right);
        assert!(matches!(pick(&mut app), Some(Subject::Enemy { hp: 9, .. })));
        app.insert_resource(OccluderFaces::new(vec![OccluderFaceInfo {
            normal: Vec3::Z,
            plane_dist: -500.,
            vertices: [(-20., -20.), (20., -20.), (20., 20.), (-20., 20.)]
                .map(|(x, y)| Vec3::new(x, y, -500.))
                .to_vec(),
        }]));
        assert!(pick(&mut app).is_none());
        app.world_mut().remove_resource::<OccluderFaces>();
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .release(MouseButton::Right);
        assert!(pick(&mut app).is_none());
    }
}
