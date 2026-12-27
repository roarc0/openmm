//! New game story panel. Compose once, scroll the cropped image at runtime.
use bevy::prelude::*;
use image::{DynamicImage, RgbaImage};

use super::bindings::CroppedImage;
use crate::mm6::assets::GameAssets;

pub(super) fn compose(game: &GameAssets, background: &mut DynamicImage) {
    let Some(font) = game.lod().font("quick.fnt") else {
        return;
    };
    let width = background.width();
    let mut lines = Vec::new();
    for paragraph in openmm_data::evt::parse_str_table(game.assets(), "intro") {
        if paragraph.trim().is_empty() {
            lines.push(String::new());
        } else {
            crate::mm6::game::ui::journal::wrap(&paragraph, |s| font.measure(s) <= width as i32 - 20, &mut lines);
        }
    }
    // MM6 0x452e33 and 0x452ea0 draw the shadow one row lower than the foreground.
    for (row, line) in lines.iter().enumerate().filter(|(_, s)| !s.is_empty()) {
        let y = row as i64 * (i64::from(font.height) - 3);
        let (w, h, mut pixels) = font.render_text(line, [239, 231, 156, 255]);
        let x = (i64::from(width) - i64::from(w)) / 2;
        for pixel in pixels.as_chunks_mut::<4>().0 {
            if pixel[3] != 0 {
                pixel[3] = 255;
            }
        }
        if let Some(text) = RgbaImage::from_raw(w, h, pixels) {
            let shadow = RgbaImage::from_fn(w, h, |i, j| image::Rgba([0, 0, 0, text[(i, j)][3]]));
            image::imageops::overlay(background, &shadow, x, y + 1);
            image::imageops::overlay(background, &text, x, y);
        }
    }
}

#[derive(Component)]
pub(super) struct Prologue {
    pub narration: Option<String>,
    pub height: f32,
    pub elapsed: std::time::Duration,
}

// MM6 0x452fba and 0x453217 hold for 29 seconds then advance one row every 50 ms.
fn offset(elapsed: std::time::Duration, max: f32) -> f32 {
    ((elapsed.as_millis().saturating_sub(29_000) / 50) as f32).min(max.max(0.0))
}

/// Keep the voice on a child so leaving the story immediately stops playback.
pub(super) fn narrate(
    mut commands: Commands,
    panels: Query<(Entity, &Prologue), Added<Prologue>>,
    manager: Option<ResMut<crate::mm6::game::sound::SoundManager>>,
    mut audio: ResMut<Assets<AudioSource>>,
    cfg: Res<crate::system::config::GameConfig>,
) {
    let Some(mut manager) = manager else { return };
    for (entity, panel) in &panels {
        if let Some(name) = panel.narration.as_deref()
            && let Some(id) = manager.dsounds.get_by_name(name).map(|s| s.sound_id)
            && let Some(handle) = manager.load_sound(id, &mut audio)
        {
            commands.spawn((
                ChildOf(entity),
                AudioPlayer(handle),
                PlaybackSettings::DESPAWN.with_volume(bevy::audio::Volume::Linear(cfg.sfx_volume)),
            ));
        }
    }
}

pub(super) fn scroll(time: Res<Time<Real>>, mut panels: Query<(&mut Node, &CroppedImage, &mut Prologue)>) {
    for (mut node, crop, mut panel) in &mut panels {
        panel.elapsed += time.delta();
        let top = Val::Percent(-100.0 * offset(panel.elapsed, panel.height - crop.crop_h) / crop.crop_h);
        if node.top != top {
            node.top = top;
        }
    }
}

#[test]
fn prologue_waits_then_stops_at_the_last_row() {
    use std::time::Duration;
    assert_eq!(offset(Duration::from_secs(29), 580.), 0.);
    assert_eq!(offset(Duration::from_millis(29050), 580.), 1.);
    assert_eq!(offset(Duration::from_secs(30), 580.), 20.);
    assert_eq!(offset(Duration::from_secs(90), 580.), 580.);
}

#[test]
#[ignore = "requires installed MM6 story artwork, narration and music"]
fn installed_prologue_playback() {
    use super::ui_assets::UiAssets;
    use crate::mm6::game::sound::SoundManager;
    use crate::system::config::GameConfig;
    let game = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let manager = SoundManager::from_game_assets(&game).unwrap();
    use super::runtime::{ScreenLayer, ScreenLayers};
    use crate::mm6::game::sound::music::MusicVolume;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::window::{CursorOptions, PrimaryWindow};
    let mut app = App::new();
    app.init_resource::<GameConfig>()
        .insert_resource(manager)
        .insert_resource(game)
        .init_resource::<Time<Real>>()
        .init_resource::<Assets<AudioSource>>()
        .init_resource::<Assets<Image>>()
        .init_resource::<ScreenLayers>()
        .add_systems(Update, (narrate, scroll));
    let load = |In(id): In<&'static str>,
                mut commands: Commands,
                mut layers: ResMut<ScreenLayers>,
                entities: Query<(Entity, &ScreenLayer, Has<MusicVolume>)>,
                game: Res<GameAssets>,
                mut images: ResMut<Assets<Image>>,
                mut audio: ResMut<Assets<AudioSource>>,
                mut cursor: Query<&mut CursorOptions, With<PrimaryWindow>>| {
        super::setup::load_screen_replace_all(
            id,
            &mut commands,
            &mut layers,
            &entities,
            &mut UiAssets::default(),
            &game,
            &mut images,
            &mut audio,
            &GameConfig::default(),
            &mut cursor,
            &mut None,
        );
    };
    app.world_mut().run_system_once_with(load, "segue").unwrap();
    app.update();
    let world = app.world_mut();
    let (panel, image, child) = world
        .query_filtered::<(Entity, &ImageNode, &Children), With<Prologue>>()
        .single(world)
        .unwrap();
    let size = world.resource::<Assets<Image>>().get(&image.image).unwrap().size();
    let voice = child[0];
    let handle = &world.get::<AudioPlayer>(voice).unwrap().0;
    let clip = world.resource::<Assets<AudioSource>>().get(handle).unwrap();
    use bevy::audio::Decodable;
    let samples = clip.decoder().count();
    assert_eq!(
        world
            .resource::<SoundManager>()
            .dsounds
            .get_by_name("intro")
            .unwrap()
            .sound_id,
        999
    );
    assert!(samples > 0);
    assert_eq!(size, UVec2::new(512, 900));
    world
        .resource_mut::<Time<Real>>()
        .advance_by(std::time::Duration::from_secs(31));
    app.update();
    let world = app.world_mut();
    assert_eq!(world.get::<Node>(panel).unwrap().top, Val::Percent(-12.5));
    assert_eq!(world.query::<&AudioPlayer>().iter(world).count(), 2);
    let music = world
        .query_filtered::<Entity, With<MusicVolume>>()
        .single(world)
        .unwrap();
    assert_eq!(world.resource::<ScreenLayers>().screens["segue"].sound.id(), "10");
    world.run_system_once_with(load, "makeme").unwrap();
    assert!(world.get_entity(voice).is_err());
    assert_eq!(world.get::<ScreenLayer>(music).unwrap().0, "makeme");
    assert_eq!(world.query::<&AudioPlayer>().iter(world).count(), 1);
    // Inspect the actual spawned input nodes, including dynamically sized labels.
    use super::{interaction::InputNode, runtime::RuntimeElement};
    use crate::mm6::game::ui::party_creation::{ATTRIBUTES, CreationAction};
    let mut query = world.query::<(&RuntimeElement, &InputNode)>();
    let screen = &world.resource::<ScreenLayers>().screens["makeme"];
    let mut hit = |x: usize, y: usize| {
        query
            .iter(world)
            .filter_map(|(element, input)| {
                let node = world.get::<Node>(input.0)?;
                let (Val::Percent(l), Val::Percent(t), Val::Percent(w), Val::Percent(h)) =
                    (node.left, node.top, node.width, node.height)
                else {
                    return None;
                };
                let px = x as f32 * 100. / 640. - l;
                let py = y as f32 * 100. / 480. - t;
                if !(0. ..w).contains(&px) || !(0. ..h).contains(&py) {
                    return None;
                }
                Some((
                    world.get::<ZIndex>(input.0)?.0,
                    CreationAction::parse(screen.elements[element.index].on_click().first()?)?,
                ))
            })
            .max_by_key(|pair| pair.0)
            .map(|pair| pair.1)
    };
    for i in 0..4 {
        let dx = 158 * i;
        assert_eq!(hit(dx + 40, 70), Some(CreationAction::Member(i)));
        assert_eq!(hit(dx + 135, 38), Some(CreationAction::Portrait(i, 1)));
        assert_eq!(hit(dx + 40, 130), Some(CreationAction::Name(i)));
        assert_eq!(hit(dx + 45, 363), Some(CreationAction::Remove(i, 1)));
        for (row, stat) in ATTRIBUTES.into_iter().enumerate() {
            for x in [36, 100, 130] {
                assert_eq!(
                    hit(dx + x, 168 + 16 * row),
                    Some(CreationAction::Attribute(stat, Some(i)))
                );
            }
        }
    }
    for i in 0..9 {
        assert_eq!(
            hit(268 + 80 * (i % 3), 424 + 16 * (i / 3)),
            Some(CreationAction::Skill(i))
        );
    }
    world.run_system_once_with(load, "menu").unwrap();
    assert!(world.get_entity(music).is_err());
}
