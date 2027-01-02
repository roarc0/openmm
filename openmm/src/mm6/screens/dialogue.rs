//! NPC speech and building panel layout in the original 640×480 coordinate system.
use bevy::prelude::*;
use image::{RgbaImage, imageops::overlay};
use openmm_data::assets::Font;

use super::{
    PropertySource, REF_H, REF_W,
    fonts::GameFonts,
    runtime::{RuntimeElement, RuntimeText},
};
use crate::mm6::game::actors::npc_dialogue::NpcProfile;

#[derive(Component)]
pub(super) struct DialogueText;

struct Block<'a> {
    font: &'a Font,
    lines: Vec<String>,
    width: u32,
}

impl<'a> Block<'a> {
    fn new(font: &'a Font, text: &str, width: u32) -> Self {
        let mut lines = Vec::new();
        for paragraph in text.lines() {
            if paragraph.trim().is_empty() {
                lines.push(String::new());
                continue;
            }
            crate::mm6::game::ui::journal::wrap(paragraph, |s| font.measure(s) < width as i32, &mut lines);
        }
        Self { font, lines, width }
    }

    // 0x442eb8 measures each line at font height minus three.
    fn stride(&self) -> u32 {
        u32::from(self.font.height).saturating_sub(3).max(1)
    }

    fn height(&self) -> u32 {
        self.stride() * self.lines.len() as u32
    }

    fn paint(&self, color: [u8; 4], centered: bool) -> Image {
        let mut canvas = RgbaImage::new(self.width, self.height() + 3);
        for (i, line) in self.lines.iter().enumerate() {
            if line.is_empty() {
                continue;
            }
            let (w, h, bytes) = self.font.render_text(line, color);
            let x = if centered { self.width.saturating_sub(w) / 2 } else { 0 };
            if let Some(bitmap) = RgbaImage::from_raw(w, h, bytes) {
                overlay(&mut canvas, &bitmap, x.into(), i as i64 * i64::from(self.stride()));
            }
        }
        let mut image = crate::mm6::assets::rgba8_to_bevy_image(canvas);
        image.sampler = bevy::image::ImageSampler::nearest();
        image
    }
}

// 0x4977df–0x49783b centers only the available options, leaving at most 32 pixels per gap.
fn choice_positions(heights: &[u32]) -> Vec<u32> {
    if heights.is_empty() {
        return Vec::new();
    }
    let count = heights.len() as u32;
    let free = 174u32.saturating_sub(heights.iter().sum());
    let gap = (free / count).min(32);
    let mut y = 138 + (free - gap * count) / 2 + gap - gap / 2;
    heights
        .iter()
        .map(|&height| {
            let top = y;
            y += height + gap.saturating_sub(1);
            top
        })
        .collect()
}

/// Return each choice's top and rendered height in the 640×480 UI.
fn panel_rows(screen: &str, bounds: (f32, f32, f32, f32), heights: &[u32]) -> Vec<(f32, f32)> {
    let total = heights.iter().sum::<u32>();
    // Leave room for the bottom three pixels of the last glyph before the exit button.
    if screen == "transition"
        && let [height] = heights
    {
        let (_, y, _, h) = bounds;
        let size = (*height + 3) as f32;
        return vec![(y + (h - size).max(0.) * 0.5, size.min(h))];
    }
    if total + 3 > 170 {
        let scale = 170. / (total + 3) as f32;
        let mut y = 138.;
        return heights
            .iter()
            .map(|&height| {
                let top = y;
                y += height as f32 * scale;
                (top, (height + 3) as f32 * scale)
            })
            .collect();
    }
    // 0x49a3ef centers one offer in the training region.
    if screen == "training"
        && let [height] = heights
    {
        let (_, y, _, h) = bounds;
        return vec![(y + ((h - *height as f32) * 0.5).trunc(), (*height + 3) as f32)];
    }
    // 0x49d0ef and 0x49d55e draw the fare at 146 and leave a blank line before each route.
    let positions = if screen == "travel" && heights.len() > 1 && total <= 159 {
        let gap = ((159 - total) / (heights.len() as u32 - 1)).min(16);
        let mut y = 146;
        heights
            .iter()
            .map(|height| {
                let top = y;
                y += height + gap;
                top
            })
            .collect()
    } else {
        choice_positions(heights)
    };
    // Traveler’s Supply places its two actions half a line above NPC topics.
    let rise = if screen == "general_store" && heights.len() == 2 {
        8
    } else {
        0
    };
    positions
        .into_iter()
        .zip(heights)
        .map(|(top, h)| ((top - rise) as f32, (h + 3) as f32))
        .collect()
}

// VI 0x4be7f8 fills three rows, splitting the middle, bottom, then top as needed.
pub(super) fn portrait_position(count: usize, mut slot: usize) -> (f32, f32) {
    for (row, split) in [count >= 6, count >= 4, count >= 5].into_iter().enumerate() {
        let columns = if split { 2 } else { 1 };
        if slot < columns {
            let x = if split { 486. + slot as f32 * 78. } else { 525. };
            return (x, 34. + 95. * row as f32);
        }
        slot -= columns;
    }
    unreachable!("the building panel holds at most six portraits")
}

pub(super) fn place(node: &mut Node, x: f32, y: f32, w: f32, h: f32) {
    node.left = Val::Percent(x * 100. / REF_W);
    node.top = Val::Percent(y * 100. / REF_H);
    node.width = Val::Percent(w * 100. / REF_W);
    node.height = Val::Percent(h * 100. / REF_H);
}

pub(super) fn update(
    profile: Option<Res<NpcProfile>>,
    house: Option<Res<crate::mm6::game::ui::HouseProfile>>,
    fonts: Res<GameFonts>,
    mut images: ResMut<Assets<Image>>,
    mut texts: Query<
        (
            Entity,
            &RuntimeElement,
            Ref<RuntimeText>,
            &mut Node,
            &mut ImageNode,
            &mut Visibility,
        ),
        With<DialogueText>,
    >,
    mut panels: Query<(&RuntimeElement, &mut Node, &mut ImageNode, &mut Visibility), Without<DialogueText>>,
) {
    if profile.is_none() && house.is_none() {
        return;
    }
    let relayout = profile.as_ref().is_some_and(|p| p.is_changed())
        || house.as_ref().is_some_and(|h| h.is_changed())
        || fonts.is_changed()
        || texts.iter().any(|(_, _, t, ..)| t.is_added());
    if !relayout && !texts.iter().any(|(_, _, t, ..)| t.is_changed()) {
        return;
    }
    let mut choices = [Vec::new(), Vec::new()];
    let mut panel_heights = [0.; 2];
    for (entity, element, text, mut node, mut image, mut visibility) in &mut texts {
        // Hovering a topic only changes that label's ink.
        if !relayout && !text.is_changed() {
            continue;
        }
        let building = text.source.starts_with("house.");
        let value = if building {
            house
                .as_ref()
                .and_then(|h| h.resolve(text.source.trim_start_matches("house.")))
        } else {
            profile
                .as_ref()
                .and_then(|npc| npc.resolve(text.source.trim_start_matches("npc.")))
        }
        .unwrap_or_default();
        let (mut x, mut y, mut w, _) = text.bounds;
        *visibility = Visibility::Hidden;
        node.display = Display::None;
        if value.trim().is_empty() {
            continue;
        }
        let caption = text.source.strip_prefix("house.resident_").and_then(|i| i.parse().ok());
        if let (Some(slot), Some(house)) = (caption, house.as_ref()) {
            let (left, top) = portrait_position(house.picker_count(), slot);
            w = if left == 525. { 149. } else { 74. };
            x = left + 31. - (w / 2.).floor();
            y = top + 73.;
        }
        let font = if element.element_id == "name" && house.is_some() {
            "create"
        } else {
            &text.font
        };
        let Some(font) = fonts.get(font) else { continue };
        // Fit long picker names on one line so they cannot cover the next portrait.
        let width = if caption.is_some() {
            (w as u32).max(font.measure(&value).max(0) as u32 + 1)
        } else {
            w as u32
        };
        let mut block = Block::new(font, &value, width);
        if element.screen_id == "transition" && block.height() + 3 > text.bounds.3 as u32 {
            for small in ["create", "smallnum"].into_iter().filter_map(|name| fonts.get(name)) {
                block = Block::new(small, &value, w as u32);
                if block.height() + 3 <= text.bounds.3 as u32 {
                    break;
                }
            }
        }
        let reply = element.element_id == "reply";
        let mut height = block.height() as f32 + 3.;
        let top = if reply {
            // 0x497a2c–0x497b11: grow the leather up from y=352. Reflow in Create
            // if Arrus would extend past the top of the play area.
            if block.height() + 7 > 344
                && let Some(small) = fonts.get("create")
            {
                block = Block::new(small, &value, w as u32);
            }
            let panel_height = (block.height() + 7).min(344) as f32;
            panel_heights[usize::from(building)] = panel_height;
            height = panel_height - 4.;
            354. - panel_height
        } else if caption.is_some()
            || element.element_id == "name"
            || text.source == "house.proprietor"
            || element.screen_id == "bank"
        {
            y
        } else {
            // The arena borrows the advice button for its fourth difficulty.
            if element.element_id == "day_topic" && profile.as_ref().is_some_and(|p| p.arena_choices()) {
                y = 300.;
            }
            choices[usize::from(building)].push((y as u32, entity, block.height()));
            0.
        };
        if relayout {
            place(&mut node, x, top, w, height);
        }
        image.image = images.add(block.paint(text.color, text.align == "center"));
        node.display = Display::Flex;
        *visibility = Visibility::Inherited;
    }
    if !relayout {
        return;
    }
    for rows in &mut choices {
        if rows.is_empty() {
            continue;
        }
        rows.sort_unstable_by_key(|row| row.0);
        let heights: Vec<_> = rows.iter().map(|row| row.2).collect();
        let Ok((_, first, text, ..)) = texts.get(rows[0].1) else {
            continue;
        };
        let positions = panel_rows(&first.screen_id, text.bounds, &heights);
        for (&(_, entity, _), (top, height)) in rows.iter().zip(positions) {
            if let Ok((_, _, _, mut node, ..)) = texts.get_mut(entity) {
                node.top = Val::Percent(top * 100. / REF_H);
                node.height = Val::Percent(height * 100. / REF_H);
            }
        }
    }
    for (element, mut node, mut image, mut visibility) in &mut panels {
        let panel_height = match element.screen_id.as_str() {
            "npc_speak" => panel_heights[0],
            "tavern" | "travel" => panel_heights[1],
            _ => continue,
        };
        match element.element_id.as_str() {
            "dialogue_background" => {
                place(&mut node, 8., 352. - panel_height, 460., panel_height);
                image.rect = Some(Rect::new(0., 344. - panel_height, 460., 344.));
            }
            "dialogue_border" => place(&mut node, 8., 347. - panel_height, 460., 5.),
            _ => continue,
        }
        *visibility = if panel_height > 0. {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

#[test]
fn npc_reply_centers_only_visible_choices() {
    assert!(choice_positions(&[]).is_empty());
    assert_eq!(choice_positions(&[16]), [217]);
    assert_eq!(choice_positions(&[16, 32]), [185, 232]);
    assert_eq!(choice_positions(&[32, 32, 32, 32]), [145, 187, 229, 271]);
}

#[test]
#[ignore = "requires installed MM6 dialogue, fonts and icons"]
fn npc_reply_reflows_the_shipped_screen_and_preserves_choice_targets() {
    use super::{elements::spawn_runtime_element, loader::load_screen_in, runtime::ScreenLayer, ui_assets::UiAssets};
    use crate::mm6::{assets::GameAssets, system::config::GameConfig};
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let fonts = GameFonts::load(&assets);
    let reply = |id| assets.npctext().unwrap().get(id).unwrap().text.clone();
    let message = reply(374);
    let block = Block::new(fonts.get("arrus").unwrap(), &message, 445);
    assert_eq!(block.lines.len(), 12);
    assert_eq!(
        block.lines.join(" "),
        message.split_whitespace().collect::<Vec<_>>().join(" ")
    );
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/mm6/screens");
    let mut app = App::new();
    let mut images = Assets::default();
    let mut ui = UiAssets::default();
    let mut audio = Assets::default();
    for name in ["npc_speak", "training"] {
        let screen = load_screen_in(&dir, name).unwrap();
        for (i, element) in screen.elements.iter().enumerate() {
            spawn_runtime_element(
                &mut app.world_mut().commands(),
                &mut ui,
                &assets,
                &mut images,
                &GameConfig::default(),
                element,
                i,
                &screen.id,
                &ScreenLayer(screen.id.clone()),
                &mut audio,
            );
        }
    }
    let mut house = crate::mm6::game::ui::HouseProfile::default();
    house.add_service(
        crate::mm6::game::ui::house::Service::Train,
        "You need 1000 more experience to train to level 2".into(),
    );
    app.insert_resource(house);
    app.insert_resource(fonts)
        .insert_resource(images)
        .insert_resource(NpcProfile {
            greeting_text: Some(message),
            topics: [12, 32]
                .map(|id| (id, assets.npctopic().unwrap().get(id).unwrap().topic.clone()))
                .into(),
            ..default()
        })
        .add_systems(Update, update);
    app.update();
    let get = |app: &mut App, id: &str| {
        let w = app.world_mut();
        let mut query = w.query::<(&RuntimeElement, &Node, &ImageNode, &Visibility)>();
        let (_, n, img, v) = query.iter(w).find(|(e, ..)| e.element_id == id).unwrap();
        let Val::Percent(y) = n.top else { panic!() };
        (
            y * REF_H / 100.,
            w.resource::<Assets<Image>>().get(&img.image).map(|i| i.size()),
            *v,
        )
    };
    let (top, bitmap, visibility) = get(&mut app, "service_0");
    let size = bitmap.unwrap();
    assert_eq!(visibility, Visibility::Inherited);
    assert_eq!(size.x, 148);
    assert!(size.y > 35);
    assert_eq!(top.round(), 101. + ((212. - (size.y - 3) as f32) / 2.).trunc());
    assert_eq!(get(&mut app, "dialogue_background").0.round(), 153.);
    assert_eq!(get(&mut app, "reply").1, Some(UVec2::new(445, 195)));
    assert_eq!(get(&mut app, "topic_1").1, Some(UVec2::new(148, 35)));
    assert_eq!(get(&mut app, "topic_2").2, Visibility::Hidden);
    assert!(get(&mut app, "topic_0").0 < get(&mut app, "topic_1").0);
    app.world_mut().resource_mut::<NpcProfile>().greeting_text = Some(reply(93));
    app.update();
    let height = get(&mut app, "reply").1.unwrap().y;
    assert_eq!(height, 303);
    app.world_mut().resource_mut::<NpcProfile>().greeting_text = None;
    app.update();
    assert_eq!(get(&mut app, "dialogue_background").2, Visibility::Hidden);
    assert_eq!(get(&mut app, "dialogue_border").2, Visibility::Hidden);
}

#[test]
fn service_rows_follow_wrapped_text_and_leave_the_exit_clear() {
    let bounds = (483., 146., 148., 19.);
    assert_eq!(
        panel_rows("travel", bounds, &[16, 32, 16]),
        [(146., 19.), (178., 35.), (226., 19.)]
    );
    assert_eq!(
        panel_rows("general_store", bounds, &[16, 16]),
        [(185., 19.), (232., 19.)]
    );
    assert_eq!(panel_rows("temple", bounds, &[16, 16]), [(193., 19.), (240., 19.)]);
    assert_eq!(panel_rows("temple", bounds, &[16]), [(217., 19.)]);
    let rows = panel_rows("guild", bounds, &[32, 48, 48, 48, 48]);
    assert!(rows.windows(2).all(|pair| pair[0].0 < pair[1].0));
    let (top, height) = rows.last().unwrap();
    assert!(top + height <= 308.001);
}
