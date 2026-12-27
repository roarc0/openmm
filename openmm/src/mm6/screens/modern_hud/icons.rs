//! The atlas is embedded so packaged builds and local previews use the same art.
use image::DynamicImage;
use std::sync::OnceLock;

const CELLS: [&str; 10] = [
    "reference",
    "notes",
    "quests",
    "magic",
    "options",
    "camp",
    "time",
    "ready",
    "danger",
    "combat",
];

pub(crate) fn icon(name: &str) -> Option<DynamicImage> {
    static SHEET: OnceLock<DynamicImage> = OnceLock::new();
    let index = CELLS.iter().position(|&cell| cell == name)? as u32;
    let sheet = SHEET.get_or_init(|| {
        image::load_from_memory(include_bytes!("../../../../assets/mm6/modern/icons.png"))
            .expect("bundled compact HUD sprites")
    });
    let side = sheet.height();
    Some(sheet.crop_imm(index * side, 0, side, side))
}

#[test]
fn atlas_cells_have_art_and_clear_corners() {
    for name in CELLS {
        let sprite = icon(name).unwrap().into_rgba8();
        assert_eq!(sprite.dimensions(), (64, 64));
        assert_eq!(sprite.get_pixel(0, 0)[3], 0);
        assert!(sprite.pixels().any(|p| p[3] == 255));
    }
}
