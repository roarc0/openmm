//! Compose the 460×344 panel in original pixels. Hit data follows the
//! transparent-index blit, including parts of a sprite outside its anchor.
use super::{
    REF_H, REF_W,
    inspection::{Inspect, Subject},
    runtime::ScreenLayers,
};
use crate::mm6::{
    assets::GameAssets,
    game::{
        events::{
            chest::{Open, Take},
            gear::appraisal_feedback,
            reactions::Reaction,
        },
        player::party::Party,
        save::ActiveSave,
        ui::{UiMode, UiState},
    },
};
use bevy::{prelude::*, window::PrimaryWindow};
use openmm_data::save::inventory::chest::Chest;

#[derive(Component)]
pub(super) struct Board;
#[derive(Default)]
pub(super) struct Picks(Vec<Option<(usize, u16)>>);

const WIDTH: usize = 460;
const HEIGHT: usize = 344;
/// 0x41eba1 rounds icons to a 32-pixel footprint with 13 pixels of overhang.
fn center(size: u32) -> i64 {
    let size = i64::from(size);
    (((size.max(14) - 14) / 32 + 1) * 32 - size) >> 1
}

#[test]
#[ignore = "uses the installed DCHEST, icons and D01 map delta"]
fn original_chest_art_and_item_pixels() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let map = openmm_data::utils::MapName::try_from("d01.blv").unwrap();
    use openmm_data::save::party::{PARTY_BIN_SIZE, SaveParty};
    let mut party = SaveParty::parse(&[0; PARTY_BIN_SIZE]);
    let mut chest = Chest::load(assets.assets(), &mut party, None, &map, 1, |_| 0).unwrap();
    let item = chest.items().next().unwrap();
    for picture in 0..8 {
        chest.picture = picture;
        let (image, hits) = paint(&assets, &chest).unwrap();
        assert_eq!(image.size(), UVec2::new(460, 344));
        assert!(hits.0.contains(&Some(item)));
        assert_eq!(hits.0[0], None);
    }
    assert_eq!((center(12), center(44), center(46)), (10, -6, 9));
}

fn paint(assets: &GameAssets, chest: &Chest) -> Option<(Image, Picks)> {
    // MM6.exe 0x41eaad reads absolute screen coordinates from 0x4bd14c/16c.
    let (left, top) = match chest.picture {
        1 | 2 | 6 => (18, 30),
        _ => (42, 34),
    };
    let mut canvas = assets
        .lod()
        .icon(&format!("chest{:02}", chest.picture.checked_add(1)?))?
        .into_rgba8();
    let db = assets.data().items_table.as_ref()?;
    let mut hits = vec![None; WIDTH * HEIGHT];
    for (cell, id) in chest.items() {
        let Some(icon) = db.get(id).and_then(|i| assets.lod().item_icon(&i.pic_file)) else {
            continue;
        };
        if chest.width == 0 || cell / chest.width >= chest.height {
            continue;
        }
        let mut rgba = icon.into_rgba8();
        if let Some(item) = chest.inspect(cell) {
            super::item_tint::apply(&mut rgba, item.identified() || (197..=199).contains(&id), item.broken());
        }
        let x = left - 8 + 32 * (cell % chest.width) as i64 + center(rgba.width());
        let y = top - 8 + 32 * (cell / chest.width) as i64 + center(rgba.height());
        image::imageops::overlay(&mut canvas, &rgba, x, y);
        for (u, v, pixel) in rgba.enumerate_pixels() {
            let (px, py) = (x + i64::from(u), y + i64::from(v));
            if pixel[3] != 0 && (0..WIDTH as i64).contains(&px) && (0..HEIGHT as i64).contains(&py) {
                hits[py as usize * WIDTH + px as usize] = Some((cell, id));
            }
        }
    }
    let mut image = crate::mm6::assets::rgba8_to_bevy_image(canvas);
    image.sampler = bevy::image::ImageSampler::nearest();
    Some((image, Picks(hits)))
}

pub(super) fn update(
    layers: Res<ScreenLayers>,
    open: Option<Res<Open>>,
    mut save: ResMut<ActiveSave>,
    party: Res<Party>,
    time: Res<Time>,
    mut inspect: MessageWriter<Inspect>,
    mut reactions: MessageWriter<Reaction>,
    assets: Res<GameAssets>,
    mut ui: ResMut<UiState>,
    mut picks: Local<Picks>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut images: ResMut<Assets<Image>>,
    mut boards: Query<(&mut ImageNode, &mut Visibility), With<Board>>,
    mut requests: MessageWriter<Take>,
) {
    if ui.mode != UiMode::Chest || layers.top_modal_id() != Some("chest") {
        if !picks.0.is_empty() {
            picks.0.clear();
            ui.footer.clear();
        }
        return;
    }
    let (Some(open), Ok(window), Ok((mut image, mut vis))) = (open, windows.single(), boards.single_mut()) else {
        return;
    };
    if picks.0.is_empty() || open.is_changed() || image.is_added() {
        let Some(chest) = save.loaded_chest(&open.map, open.id) else {
            return;
        };
        let Some((surface, mask)) = paint(&assets, chest) else {
            return;
        };
        *picks = mask;
        image.image = images.add(surface);
        *vis = Visibility::Inherited;
        if !mouse.pressed(MouseButton::Right) {
            return;
        }
    }
    let Some(pos) = window.cursor_position() else { return };
    let point = pos * Vec2::new(REF_W / window.width(), REF_H / window.height()) - Vec2::splat(8.);
    let item = if (0.0..WIDTH as f32).contains(&point.x) && (0.0..HEIGHT as f32).contains(&point.y) {
        picks.0[point.y as usize * WIDTH + point.x as usize]
    } else {
        None
    };
    if let Some((cell, id)) = item {
        let Some(db) = assets.data().items_table.as_ref() else {
            return;
        };
        let Some(mut item) = save
            .loaded_chest(&open.map, open.id)
            .and_then(|c| c.inspect(cell))
            .filter(|i| i.id == id)
        else {
            return;
        };
        if mouse.pressed(MouseButton::Right) {
            if mouse.just_pressed(MouseButton::Right)
                && party.capable(party.active)
                && !(197..=199).contains(&id)
                && (!item.identified() || item.broken())
                && let Some(after) = save.examine_chest(&open.map, open.id, cell, party.active, db)
            {
                appraisal_feedback(
                    item,
                    after,
                    party.active,
                    &assets,
                    &mut reactions,
                    &mut ui,
                    time.elapsed_secs_f64(),
                );
                if after != item {
                    picks.0.clear();
                    item = after;
                }
            }
            inspect.write(Inspect(Subject::Item(item), point + Vec2::splat(8.)));
        }
        if let Some(info) = db.get(id) {
            ui.footer.set(info.display_name(item.identified()));
        }
        if !mouse.pressed(MouseButton::Right) && mouse.just_pressed(MouseButton::Left) {
            requests.write(Take {
                chest: open.id,
                cell,
                item: id,
            });
        }
    } else {
        ui.footer.clear();
    }
}

#[test]
#[ignore = "installed MM6 chest art and campaign"]
fn chest_hold_inspects_every_frame_but_reacts_once_per_press() {
    use crate::mm6::game::events::reactions::Kind;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    let map = openmm_data::utils::MapName::try_from("d01.blv").unwrap();
    let (chest, party) = save.chest(assets.assets(), &map, 1).unwrap();
    party.characters[0].skills[21] = 0;
    party.characters[1].skills[21] = 131;
    let mut record = [0u8; 28];
    record[0] = 2;
    *chest = ron::from_str(&format!(
        "(picture:0,flags:0,width:9,height:9,entries:[(cell:0,record:{})])",
        ron::to_string(&record).unwrap()
    ))
    .unwrap();
    let (_, hits) = paint(&assets, chest).unwrap();
    let pixel = hits.0.iter().position(Option::is_some).unwrap();
    let mut window = Window::default();
    window.resolution.set(REF_W, REF_H);
    window.set_cursor_position(Some(Vec2::new(
        (pixel % WIDTH) as f32 + 8.5,
        (pixel / WIDTH) as f32 + 8.5,
    )));
    let mut app = App::new();
    app.init_resource::<Time>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Assets<Image>>()
        .init_resource::<ScreenLayers>()
        .init_resource::<UiState>()
        .init_resource::<Party>()
        .insert_resource(Open {
            map: map.clone(),
            id: 1,
        })
        .insert_resource(assets)
        .insert_resource(save)
        .add_message::<Take>()
        .add_message::<Inspect>()
        .add_message::<Reaction>()
        .add_systems(Update, update);
    let w = app.world_mut();
    w.spawn((window, PrimaryWindow));
    w.spawn((Board, ImageNode::default(), Visibility::Inherited));
    w.resource_mut::<UiState>().mode = UiMode::Chest;
    let mut layers = w.resource_mut::<ScreenLayers>();
    layers
        .screens
        .insert("chest".into(), super::loader::load_screen("chest").unwrap());
    layers.order.push("chest".into());
    for (member, press) in [(0, true), (0, false), (1, true), (1, false)] {
        let w = app.world_mut();
        let mut party = w.resource_mut::<Party>();
        party.active = member;
        party.members[member].hp = 10;
        party.members[member].conditions = 0;
        let mut mouse = w.resource_mut::<ButtonInput<MouseButton>>();
        mouse.clear();
        if press {
            mouse.release(MouseButton::Right);
            mouse.press(MouseButton::Right);
        }
        app.update();
        let w = app.world_mut();
        let stored = w
            .resource::<ActiveSave>()
            .loaded_chest(&map, 1)
            .unwrap()
            .inspect(0)
            .unwrap();
        assert_eq!(stored.identified(), member == 1);
        let popup = w.resource_mut::<Messages<Inspect>>().drain().next().unwrap();
        assert!(popup.0 == Subject::Item(stored));
        let events = w.resource_mut::<Messages<Reaction>>().drain().collect::<Vec<_>>();
        assert_eq!(events.len(), usize::from(press));
        if press {
            assert_eq!(events[0].member, member);
            assert!(matches!(events[0].kind,Kind::Animation(id) if id==if member==0 {9} else {7}));
        }
        assert!(w.resource::<Messages<Take>>().is_empty());
    }
}
