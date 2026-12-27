use super::*;
use crate::{
    mm6::screens::load_screen,
    system::config::{GameConfig, Profile},
};

#[test]
fn switching_to_modern_starts_with_the_original_hud() {
    let mut cfg = GameConfig::default();
    cfg.apply_profile(Profile::Modern);
    assert!(!cfg.use_modern_hud());
    cfg.modern_hud = true;
    assert!(cfg.use_modern_hud());
    cfg.apply_profile(Profile::Classic);
    assert!(!cfg.use_modern_hud());
    cfg.apply_profile(Profile::Custom);
    assert!(cfg.use_modern_hud());
    cfg.apply_profile(Profile::Modern);
    assert!(!cfg.use_modern_hud());
}

#[test]
fn gameplay_actions_survive_reflow_inside_the_canvas() {
    for id in ["ingame", "playing"] {
        let base = load_screen(id).unwrap();
        let mut hud = base.clone();
        arrange(&mut hud);
        assert_eq!(hud.keys, base.keys);
        for button in base.elements.iter().filter(|e| !e.on_click().is_empty()) {
            if matches!(button.id(), "icons/BUTTBK3" | "icons/BUTTBK4") {
                let mut main = load_screen("ingame").unwrap();
                arrange(&mut main);
                assert!(main.elements.iter().any(|e| e.on_click() == button.on_click()));
                continue;
            }
            let item = hud.elements.iter().find(|e| e.id() == button.id()).unwrap();
            assert_eq!(item.on_click(), button.on_click());
            assert_eq!(item.on_hover(), button.on_hover());
            let image = item.as_image().unwrap();
            assert!(image.hit_area.is_none());
            let (x, y) = image.position;
            assert!(x >= 0. && y >= 0. && x + image.size.0 <= 640. && y + image.size.1 <= 480.);
        }
    }
}

#[test]
fn minimap_centers_the_arrow_and_keeps_cardinal_labels() {
    let mut hud = load_screen("ingame").unwrap();
    arrange(&mut hud);
    let get = |id: &str| hud.elements.iter().find(|e| e.id() == id).unwrap();
    assert!(get("hourglass").as_image().unwrap().z < 0);
    for id in ["location", "clock"] {
        assert!(
            get(id).as_text().unwrap().z < 0,
            "{id} must sit behind modal backgrounds"
        );
    }
    let map = get("minimap").as_image().unwrap();
    let arrow = get("icons/MAPDIR2").as_image().unwrap();
    assert_eq!(
        Vec2::from(map.position) + Vec2::new(map.crop_w, map.crop_h) * 0.5,
        Vec2::from(arrow.position) + Vec2::from(arrow.size) * 0.5
    );
    for id in ["north", "south", "west", "east", "clock", "location", "food", "gold"] {
        assert!(get(id).as_text().is_some());
    }
    assert!(
        hud.elements
            .iter()
            .all(|e| !e.id().to_ascii_lowercase().contains("border"))
    );
}

#[test]
fn round_map_tracks_zoom_and_clips_wizard_eye() {
    let mut map = map::RoundMap::default();
    let mut node = Node::default();
    let mut image = ImageNode::default();
    let center = Vec2::new(0.35, 0.7);
    for span in [0.4, 0.2] {
        map.update(
            &mut node,
            &mut image,
            Vec2::new(172., 150.),
            center,
            span,
            Vec2::splat(512.),
        );
        assert_eq!(node.width, node.height);
        assert!(image.rect.unwrap().center().abs_diff_eq(center * 512., 0.001));
        assert!(map.marker(center).unwrap().abs_diff_eq(Vec2::splat(0.5), 0.001));
        assert!(map.marker(center + Vec2::splat(span * 0.4)).is_none());
        assert!(map.marker(center + Vec2::X * span * 0.4).is_some());
    }
}

#[test]
fn overlay_uses_the_entire_letterboxed_view() {
    use crate::mm6::{game::rendering::viewport::viewport_rect, screens::ui_assets::UiAssets};
    let mut ui = UiAssets::default();
    let mut window = Window::default();
    window.resolution.set(1200., 720.);
    let cfg = GameConfig {
        aspect_ratio: "4:3".into(),
        ..default()
    };
    let classic = viewport_rect(&window, &cfg, &ui);
    ui.modern_hud = true;
    let full = viewport_rect(&window, &cfg, &ui);
    assert_eq!(full, (120., 0., 960., 720.));
    assert!(classic.2 < full.2 && classic.3 < full.3);
}

#[test]
#[ignore = "requires installed MM6 archives"]
fn archive_fonts_and_resource_art_resolve() {
    use crate::mm6::assets::GameAssets;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    for name in ["apple", "coinSM", "MANAFULL", "HITSFULL"] {
        assert!(assets.lod().icon(name).is_some(), "{name}");
    }
    for sprite in ["BUTTGEM", "BUTTyel", "BUTTred"] {
        let light = assets.lod().icon(sprite).unwrap();
        assert_eq!((light.width(), light.height()), (7, 10));
    }
    for font in ["lucida.fnt", "quick.fnt"] {
        assert!(assets.lod().font(font).is_some(), "{font}");
    }
}

#[test]
fn ready_lights_are_upright_and_both_meters_are_on_the_right() {
    let mut hud = load_screen("ingame").unwrap();
    arrange(&mut hud);
    let get = |id: &str| hud.elements.iter().find(|e| e.id() == id).unwrap().as_image().unwrap();
    for i in 0..4 {
        let face = get(&format!("member{i}"));
        let hp = get(&format!("member{i}_hits"));
        let mp = get(&format!("member{i}_mana"));
        let light = get(&format!("ready_{i}"));
        assert!(light.size.0 < light.size.1);
        assert!(light.position.1 + light.size.1 <= hp.position.1);
        assert!(face.position.0 + face.size.0 < hp.position.0);
        assert!(hp.position.0 + hp.size.0 < mp.position.0);
        assert_eq!(hp.position.1, mp.position.1);
        for state in ["default", "yellow", "red"] {
            let path = light.texture_for_state(state).unwrap();
            assert!(icon(path.strip_prefix("modern/").unwrap()).is_some());
        }
    }
}

#[test]
fn resources_have_separate_rows_and_messages_stay_above_the_party() {
    let mut hud = load_screen("ingame").unwrap();
    arrange(&mut hud);
    let get = |id: &str| hud.elements.iter().find(|e| e.id() == id).unwrap().as_text().unwrap();
    let (food, gold, footer) = (get("food"), get("gold"), get("footer"));
    assert_eq!(food.position.0, gold.position.0);
    assert!(food.position.1 + food.size.1 < gold.position.1);
    for label in [footer, food, gold] {
        assert_eq!(label.font_size, 14.);
    }
    assert_eq!(footer.source, "ui.footer");
    assert!(
        footer.position.1 + footer.size.1 < hud.elements.iter().find(|e| e.id() == "ready_0").unwrap().position().1
    );
}
