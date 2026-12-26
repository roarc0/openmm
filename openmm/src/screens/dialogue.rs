//! NPC speech and choice layout in the original 640×480 coordinate system.
use bevy::prelude::*;
use image::{RgbaImage, imageops::overlay};
use openmm_data::assets::Font;

use super::{
    PropertySource, REF_H, REF_W,
    fonts::GameFonts,
    runtime::{RuntimeElement, RuntimeText},
};
use crate::game::actors::npc_dialogue::NpcProfile;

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
            crate::game::ui::journal::wrap(paragraph, |s| font.measure(s) < width as i32, &mut lines);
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
            let (w, h, bytes) = self.font.render_text(line, color);
            let x = if centered { self.width.saturating_sub(w) / 2 } else { 0 };
            if let Some(bitmap) = RgbaImage::from_raw(w, h, bytes) {
                overlay(&mut canvas, &bitmap, x.into(), i as i64 * i64::from(self.stride()));
            }
        }
        let mut image = crate::assets::rgba8_to_bevy_image(canvas);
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

fn place(node: &mut Node, x: f32, y: f32, w: f32, h: f32) {
    node.left = Val::Percent(x * 100. / REF_W);
    node.top = Val::Percent(y * 100. / REF_H);
    node.width = Val::Percent(w * 100. / REF_W);
    node.height = Val::Percent(h * 100. / REF_H);
}

pub(super) fn update(
    profile: Option<Res<NpcProfile>>,
    fonts: Res<GameFonts>,
    mut images: ResMut<Assets<Image>>,
    mut texts: Query<
        (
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
    let Some(profile) = profile else { return };
    let relayout = profile.is_changed() || fonts.is_changed() || texts.iter().any(|(_, t, ..)| t.is_added());
    if !relayout && !texts.iter().any(|(_, t, ..)| t.is_changed()) {
        return;
    }
    let mut choices = Vec::new();
    let mut panel_height = 0.;
    for (element, text, mut node, mut image, mut visibility) in &mut texts {
        // Hovering a topic only changes that label's ink.
        if !relayout && !text.is_changed() {
            continue;
        }
        let value = profile
            .resolve(text.source.trim_start_matches("npc."))
            .unwrap_or_default();
        let (x, y, w, _) = text.bounds;
        *visibility = Visibility::Hidden;
        node.display = Display::None;
        if value.trim().is_empty() {
            continue;
        }
        let Some(font) = fonts.get(&text.font) else { continue };
        let mut block = Block::new(font, &value, w as u32);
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
            panel_height = (block.height() + 7).min(344) as f32;
            height = panel_height - 4.;
            354. - panel_height
        } else if element.element_id == "name" {
            y
        } else {
            choices.push((element.index, block.height()));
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
    choices.sort_unstable();
    let positions = choice_positions(&choices.iter().map(|c| c.1).collect::<Vec<_>>());
    for (element, _, mut node, ..) in &mut texts {
        if let Some(i) = choices.iter().position(|c| c.0 == element.index) {
            node.top = Val::Percent(positions[i] as f32 * 100. / REF_H);
        }
    }
    for (element, mut node, mut image, mut visibility) in &mut panels {
        if element.screen_id != "npc_speak" {
            continue;
        }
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
    use crate::{assets::GameAssets, system::config::GameConfig};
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
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/screens");
    let screen = load_screen_in(&dir, "npc_speak").unwrap();
    let mut app = App::new();
    let mut images = Assets::default();
    let mut ui = UiAssets::default();
    let mut audio = Assets::default();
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
