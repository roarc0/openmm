//! Held input publishes a snapshot each frame. Missing a frame dismisses the panel.
mod card;
mod help;
mod pause;
pub(crate) use pause::Inspecting;
pub(super) fn register(app: &mut App) {
    pause::register(app);
    app.add_systems(
        Update,
        (
            help::inspect.before(crate::mm6::game::events::gear::handle),
            animate_portrait,
        ),
    );
}
use super::{REF_H, REF_W, fonts::GameFonts, runtime::ScreenLayers};
use crate::mm6::{
    assets::GameAssets,
    game::{
        actors::{Actor, projectile::DropItem},
        events::{GENERATED_NPC_ID_BASE, MapEvents},
        interaction::{NpcInteractable, facing_rotation, raycast::billboard_hit_test},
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
    GroundItem(u16),
    Help(String, Vec<String>),
    Shop(InspectedItem, String),
    Member {
        title: String,
        face: String,
        lines: Vec<String>,
    },
    Actor {
        name: String,
        hp: i16,
        max: i16,
        frames: Vec<Handle<Image>>,
        exact: bool,
        status: Vec<&'static str>,
    },
}

// 0x41d271 scans all four item arrays for the Horn of Ros.
fn has_horn(party: &openmm_data::save::party::SaveParty) -> bool {
    party.characters.iter().any(|c| c.item_ids().any(|id| id == 435))
}

#[test]
#[ignore = "installed MM6 inventory art"]
fn inspection_horn_in_fourth_pack_unlocks_numeric_health() {
    use openmm_data::save::party::{PARTY_BIN_SIZE, SaveParty};
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut party = SaveParty::parse(&[0; PARTY_BIN_SIZE]);
    assert!(!has_horn(&party));
    assert!(party.characters[3].receive_item(assets.assets(), 435));
    assert!(has_horn(&party));
    assert!(party.characters[3].surrender(435));
    assert!(!has_horn(&party));
}

// Animate the front-facing idle pose on real time while combat is paused.
#[derive(Component)]
struct Portrait(Vec<Handle<Image>>);
fn animate_portrait(time: Res<Time<Real>>, mut poses: Query<(&Portrait, &mut ImageNode)>) {
    for (frames, mut image) in &mut poses {
        let frame = &frames.0[(time.elapsed_secs_f64() * 8.) as usize % frames.0.len()];
        if &image.image != frame {
            image.image = frame.clone();
        }
    }
}

#[derive(Message)]
pub(super) struct Inspect(pub Subject, pub Vec2);

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct InspectionView<'w, 's> {
    hud: super::modern_hud::HudPointer<'w, 's>,
    window: Query<'w, 's, (&'static Window, &'static CursorOptions), With<PrimaryWindow>>,
    camera: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<PlayerCamera>>,
    materials: Option<Res<'w, Assets<crate::mm6::game::sprites::material::SpriteMaterial>>>,
    cfg: Res<'w, GameConfig>,
    ui_assets: Res<'w, super::ui_assets::UiAssets>,
    layers: Res<'w, ScreenLayers>,
    ui: Res<'w, UiState>,
    save: Option<Res<'w, crate::mm6::game::save::ActiveSave>>,
    events: Option<Res<'w, MapEvents>>,
    assets: Option<Res<'w, GameAssets>>,
    clock: Option<Res<'w, crate::mm6::game::state::GameTime>>,
}

fn npc_title(view: &InspectionView, npc: &NpcInteractable) -> Option<String> {
    let events = view.events.as_ref()?;
    let id = i32::from(npc.npc_id);
    let (name, job) = if id >= GENERATED_NPC_ID_BASE {
        let n = events.generated_npcs.get(&id)?;
        (&n.name, n.profession_id)
    } else {
        let n = events.npc_table.as_ref()?.get(id)?;
        (&n.name, n.profession_id)
    };
    if name.is_empty() {
        return None;
    }
    let data = view.assets.as_ref()?.data();
    let profession = u16::try_from(job)
        .ok()
        .filter(|&j| j > 0)
        .and_then(|j| data.prof_table.as_ref()?.get(j));
    Some(profession.map_or_else(|| name.clone(), |p| data.text.npc_title(name, &p.name)))
}

pub(super) fn inspect_actor(
    mouse: Res<ButtonInput<MouseButton>>,
    input: crate::mm6::game::controls::Controls,
    view: InspectionView,
    actors: Query<(&Actor, &GlobalTransform, &SpriteSheet, Option<&NpcInteractable>)>,
    drops: Query<(&DropItem, &GlobalTransform)>,
    mut walls: Option<ResMut<OccluderFaces>>,
    mut inspect: MessageWriter<Inspect>,
) {
    let stick = input.held(crate::mm6::game::controls::Action::Inspect);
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
    let (x, y, w, h) = crate::mm6::game::rendering::viewport::viewport_rect(window, &view.cfg, &view.ui_assets);
    let viewport = Rect::from_corners(Vec2::new(x, y), Vec2::new(x + w, y + h));
    let (dir, point) = if stick || cursor.grab_mode != CursorGrabMode::None {
        (*tf.forward(), viewport.center())
    } else {
        if view.ui_assets.modern_hud && view.hud.contains(window) {
            return;
        }
        let Some(p) = window.cursor_position().filter(|p| viewport.contains(*p)) else {
            return;
        };
        let Some(dir) = crate::mm6::game::rendering::viewport::pointer_direction(camera, tf, viewport, p) else {
            return;
        };
        (dir, p)
    };
    let anchor = point * Vec2::new(REF_W / window.width(), REF_H / window.height());
    let mut limit = walls
        .as_deref_mut()
        .map_or(view.cfg.draw_distance, |w| {
            w.min_hit_t_max(origin, dir, view.cfg.draw_distance)
        })
        .min(view.cfg.draw_distance);
    let mut nearest = None;
    for (actor, at, sprite, npc) in &actors {
        let center = at.translation();
        // MM6.exe 0x411683 inspects the picked actor even when the sprite is a corpse.
        if (center - origin).dot(dir) <= 0. {
            continue;
        }
        let Some((center, w, h)) = sprite.display_bounds(center) else {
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
            nearest = Some((actor, npc, sprite));
        }
    }
    if let Some(id) = crate::mm6::game::interaction::nearest_drop(&drops, origin, dir, limit) {
        inspect.write(Inspect(Subject::GroundItem(id), anchor));
    } else if let Some((actor, npc, sprite)) = nearest {
        let frames = sprite
            .states
            .first()
            .into_iter()
            .flatten()
            .filter_map(|frame| view.materials.as_ref()?.get(&frame[0])?.base.base_color_texture.clone())
            .collect();
        let ticks = view.clock.as_ref().map_or(0, |t| t.ticks());
        let e = &actor.effects;
        let status = [
            (e.stoned(ticks), "Stoned"),
            (e.incapacitated(ticks) && !e.stoned(ticks), "Paralyzed"),
            (e.charmed(ticks), "Charmed"),
            (e.afraid(ticks), "Afraid"),
            (e.cursed(ticks), "Cursed"),
            (e.feebleminded(ticks), "Feebleminded"),
            (e.slowed(ticks), "Slowed"),
            (e.shrink(ticks) > 1, "Shrunk"),
        ]
        .into_iter()
        .filter_map(|(on, name)| on.then_some(name))
        .collect();
        inspect.write(Inspect(
            Subject::Actor {
                frames,
                name: npc
                    .and_then(|n| npc_title(&view, n))
                    .unwrap_or_else(|| actor.name.clone()),
                hp: actor.hp,
                max: actor.max_hp,
                exact: view.save.as_ref().is_some_and(|s| has_horn(&s.party)),
                status,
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
        let mut image = crate::mm6::assets::rgba8_to_bevy_image(bitmap);
        image.sampler = bevy::image::ImageSampler::nearest();
        let size = image.size_f32();
        let id = commands
            .spawn((
                ImageNode::new(images.add(image)),
                GlobalZIndex(1100),
                bevy::ui::FocusPolicy::Pass,
            ))
            .id();
        if let Subject::Actor { frames, .. } = subject
            && let Some(first) = frames.first()
        {
            let dims = images.get(first).map_or(Vec2::ONE, Image::size_f32);
            let scaled = dims * (subject.figure_height() / dims.y.max(1.)).min(228. / dims.x.max(1.));
            commands.entity(id).with_child((
                Portrait(frames.clone()),
                ImageNode::new(first.clone()),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(50. - 50. * scaled.x / size.x),
                    top: Val::Percent((244. - scaled.y) * 100. / size.y),
                    width: Val::Percent(scaled.x * 100. / size.x),
                    height: Val::Percent(scaled.y * 100. / size.y),
                    ..default()
                },
                bevy::ui::FocusPolicy::Pass,
            ));
        }
        *current = Some((subject.clone(), id, size));
    }
    let (_, id, size) = current.as_ref().unwrap();
    let (x, y) = match subject {
        Subject::Member { .. } => (38., 60.),
        _ => (
            if point.x > REF_W / 2. {
                point.x - size.x - 30.
            } else {
                point.x + 30.
            },
            40.,
        ),
    };
    let x = x.clamp(0., (REF_W - size.x).max(0.));
    let y = f32::min(y, (REF_H - size.y).max(0.));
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
                    Subject::Actor {
                        frames: vec![],
                        name: "Goblin".into(),
                        hp,
                        max: 10,
                        exact: false,
                        status: vec![],
                    },
                    Vec2::new(638., 478.),
                ));
            }
            app.update();
            let world = app.world_mut();
            let mut query = world.query::<(&ImageNode, &Node)>();
            let (image, node) = query.single(world).ok()?;
            assert_eq!(node.left, Val::Percent(352. / REF_W * 100.));
            assert_eq!(node.top, Val::Percent(40. / REF_H * 100.));
            Some(image.image.id())
        };
        let first = frame(&mut app, Some(10)).unwrap();
        assert_eq!(frame(&mut app, Some(10)), Some(first));
        assert_ne!(frame(&mut app, Some(3)).unwrap(), first);
        assert!(frame(&mut app, Some(0)).is_some());
        assert!(frame(&mut app, None).is_none());
    }

    #[test]
    fn inspection_picks_a_visible_corpse_until_removed_then_the_nearest_civilian() {
        use crate::mm6::game::{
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
            .add_systems(Update, inspect_actor);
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
        let [_, _, corpse] = [(-1200., 20), (-900., 9), (-200., 10)].map(|(z, hp)| {
            let position = Vec3::new(0., 0., z);
            let entity = world.spawn((
                Actor::new(ActorParams {
                    name: "Goblin".into(),
                    hp,
                    move_speed: 0.,
                    position,
                    hostile: false,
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
                NpcInteractable {
                    name: "Peasant".into(),
                    npc_id: 0,
                },
                SpriteSheet::new(vec![], vec![(40., 60.)], vec![]),
            ));
            entity.id()
        });
        world.get_mut::<Actor>(corpse).unwrap().hp = 0;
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
            .press(MouseButton::Left);
        assert!(pick(&mut app).is_none());
        let mut mouse = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
        mouse.release(MouseButton::Left);
        mouse.press(MouseButton::Right);
        assert!(matches!(
            pick(&mut app),
            Some(Subject::Actor {
                hp: 0,
                exact: false,
                ..
            })
        ));
        let pickup = app
            .world_mut()
            .spawn((
                DropItem {
                    item: openmm_data::save::inventory::rewards::LootItem::Fixed(463),
                    slot: Some(0),
                    radius: 8.,
                },
                GlobalTransform::from_xyz(0., 0., -300.),
            ))
            .id();
        assert!(matches!(pick(&mut app), Some(Subject::Actor { hp: 0, .. })));
        app.world_mut().despawn(corpse);
        assert!(matches!(pick(&mut app), Some(Subject::GroundItem(463))));
        app.world_mut().despawn(pickup);
        assert!(matches!(pick(&mut app), Some(Subject::Actor { hp: 9, .. })));
        app.world_mut().spawn((
            DropItem {
                item: openmm_data::save::inventory::rewards::LootItem::Fixed(463),
                slot: None,
                radius: 8.,
            },
            GlobalTransform::from_xyz(0., 0., -505.),
        ));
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
