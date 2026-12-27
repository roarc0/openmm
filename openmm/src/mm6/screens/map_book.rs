//! Map book controls and discovery, independent of the always-visible HUD.
use crate::mm6::game::{player::Player, state::WorldState};
use bevy::prelude::*;
use openmm_data::{
    save::exploration::{Exploration, Visibility as Discovery},
    utils::MapName,
};

#[derive(Event, Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Closer,
    Farther,
    North,
    South,
    East,
    West,
}

#[derive(Component, Default)]
pub(super) struct Page {
    level: u32,
    pan: Vec2,
    masked: Option<Handle<Image>>,
}

pub(super) fn navigate(
    event: On<Command>,
    mut pages: Query<&mut Page>,
    indoor: Option<Res<crate::mm6::prepare::loading::PreparedIndoorWorld>>,
) {
    for mut page in &mut pages {
        use self::Command::*;
        let max = if indoor.is_some() { 3 } else { 2 };
        match *event.event() {
            Closer | Farther => {
                page.level = if *event.event() == Closer {
                    (page.level + 1).min(max)
                } else {
                    page.level.saturating_sub(1)
                };
                page.pan = Vec2::ZERO;
            }
            North => page.pan.y -= 1.,
            South => page.pan.y += 1.,
            East => page.pan.x += 1.,
            West => page.pan.x -= 1.,
        }
    }
}

pub(super) fn discover(
    world: Option<ResMut<WorldState>>,
    player: Query<&Transform, With<Player>>,
    mut last: Local<Option<(MapName, IVec2)>>,
) {
    let (Some(mut world), Ok(tf)) = (world, player.single()) else {
        return;
    };
    let MapName::Outdoor(odm) = &world.map.name else { return };
    // Original 0x46e990, 0x46e9a0 shift X and Y before reversing Y.
    let p = tf.translation;
    let cell = IVec2::new(64 + ((p.x as i32) >> 9), 64 - ((-p.z as i32) >> 9));
    if !world.is_added() && last.as_ref().is_some_and(|(m, c)| *m == world.map.name && *c == cell) {
        return;
    }
    *last = Some((world.map.name.clone(), cell));
    let name = odm.base_name();
    world
        .game_vars
        .exploration
        .entry(name)
        .or_default()
        .visit(cell.x, cell.y);
}

impl Page {
    // 0x438890–0x438a22. The book starts with 88 visible tiles at scale 384.
    // Zoom centers on the party. Each directional click moves one tile.
    pub(super) fn view(&mut self, player: Vec2, indoor: bool) -> Rect {
        let span = if indoor { 1. } else { 88. / 128. };
        let size = span / (1 << self.level) as f32;
        let edge = Vec2::splat((span - size) * 0.5);
        let half = Vec2::splat(0.5);
        let initial = player.clamp(half - edge, half + edge);
        let center = (initial + self.pan / 128.).clamp(half - edge, half + edge);
        self.pan = (center - initial) * 128.;
        Rect::from_center_size(center, Vec2::splat(size))
    }

    pub(super) fn texture(
        &mut self,
        source: &Handle<Image>,
        world: &WorldState,
        images: &mut Assets<Image>,
    ) -> Handle<Image> {
        let MapName::Outdoor(odm) = &world.map.name else {
            return source.clone();
        };
        self.masked
            .get_or_insert_with(|| {
                let mut view = images.get(source).unwrap().clone();
                let size = view.size();
                if let Some(data) = view.data.as_mut() {
                    let name = odm.base_name();
                    let blank = Exploration::default();
                    let explored = world.game_vars.exploration.get(&name).unwrap_or(&blank);
                    // 0x438775–0x4387b8: a dark checkerboard on the newly seen fringe.
                    for (i, pixel) in data.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                        let x = i as u32 % size.x;
                        let y = i as u32 / size.x;
                        match explored.visibility((128 * x / size.x) as i32, (128 * y / size.y) as i32) {
                            Discovery::Hidden => *pixel = [0, 0, 0, 255],
                            Discovery::Partial if (x + y) % 2 == 0 => *pixel = [12, 12, 12, 255],
                            _ => {}
                        }
                    }
                }
                images.add(view)
            })
            .clone()
    }
}

#[test]
fn outdoor_book_frames_the_center_then_zooms_and_pans_inside_it() {
    let mut page = Page::default();
    let player = Vec2::new(0.35, 0.67);
    let initial = page.view(player, false);
    assert_eq!(initial.center(), Vec2::splat(0.5));
    assert_eq!(initial.width(), 88. / 128.);
    page.level = 1;
    let closer = page.view(player, false);
    assert!((closer.width() - 44. / 128.).abs() < f32::EPSILON);
    page.pan.x += 1.;
    assert!((page.view(player, false).center().x - closer.center().x - 1. / 128.).abs() < f32::EPSILON);
    page.pan.x += 100.;
    assert_eq!(page.view(player, false).max.x, initial.max.x);
}

#[test]
fn book_buttons_use_native_zoom_limits_without_affecting_the_hud() {
    let mut app = App::new();
    app.add_observer(navigate);
    let id = app.world_mut().spawn(Page::default()).id();
    for _ in 0..4 {
        app.world_mut().trigger(Command::Closer);
    }
    app.world_mut().trigger(Command::North);
    let page = app.world().get::<Page>(id).unwrap();
    assert_eq!(page.level, 2);
    assert_eq!(page.pan, Vec2::NEG_Y);
    app.world_mut().trigger(Command::Farther);
    let page = app.world().get::<Page>(id).unwrap();
    assert_eq!(page.level, 1);
    assert_eq!(page.pan, Vec2::ZERO);
}

#[test]
#[ignore = "requires installed MM6"]
fn hud_upload_keeps_pixels_for_later_book_discovery() {
    use crate::mm6::{assets::GameAssets, system::config::GameConfig};
    use bevy::asset::RenderAssetUsages;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut images = Assets::default();
    let handle = super::ui_assets::load_map_overview("oute3", &assets, &mut images, &GameConfig::default()).unwrap();
    let image = images.get(&handle).unwrap();
    assert!(
        image
            .asset_usage
            .contains(RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD)
    );
    assert_eq!(
        image.data.as_ref().unwrap().len(),
        image.size().element_product() as usize * 4
    );
}
