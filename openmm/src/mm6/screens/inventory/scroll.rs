//! Non-consuming message scrolls. A page is part of the existing inventory
//! canvas, so the same viewport and drag coordinates apply at every scale.
use crate::mm6::{assets::GameAssets, game::ui::journal::wrap, screens::fonts::GameFonts};
use image::{
    Rgba, RgbaImage,
    imageops::{FilterType, overlay, resize},
};

const WIDTH: u32 = 468;
const MARGIN: u32 = 12;
const BODY: &str = "smallnum";
const TITLE: &str = "create";
pub(super) struct Reading {
    title: String,
    lines: Vec<String>,
    rows: usize,
    page: usize,
}
impl Reading {
    pub fn open(assets: &GameAssets, fonts: &GameFonts, id: u16) -> Option<Self> {
        let data = assets.data();
        let item = data.items_table.as_ref()?.get(id)?;
        let text = data.scroll_table.as_ref()?.message(item)?;
        let font = fonts.get(BODY)?;
        let title = fonts.get(TITLE)?;
        let rows =
            ((super::HEIGHT - 2 * MARGIN - u32::from(title.height) - 6) / u32::from(font.height)).max(1) as usize;
        let mut lines = Vec::new();
        for paragraph in text.lines() {
            if paragraph.trim().is_empty() {
                lines.push(String::new());
            } else {
                wrap(
                    paragraph,
                    |s| font.measure(s) <= (WIDTH - 2 * MARGIN) as i32,
                    &mut lines,
                );
            }
        }
        Some(Self {
            title: item.name.clone(),
            lines,
            rows,
            page: 0,
        })
    }

    pub fn next(&mut self) -> bool {
        if (self.page + 1) * self.rows >= self.lines.len() {
            return false;
        }
        self.page += 1;
        true
    }

    pub fn paint(&self, assets: &GameAssets, fonts: &GameFonts, canvas: &mut RgbaImage) {
        let Some(font) = fonts.get(BODY) else { return };
        let Some(title) = fonts.get(TITLE) else { return };
        let lines = &self.lines[self.page * self.rows..];
        let h = 2 * MARGIN + u32::from(title.height) + 6 + lines.len().min(self.rows) as u32 * u32::from(font.height);
        let mut panel = RgbaImage::from_pixel(WIDTH, h, Rgba([80, 48, 20, 255]));
        let paper = assets
            .lod()
            .icon("parchment")
            .map(|img| resize(&img.into_rgba8(), WIDTH - 4, h - 4, FilterType::Nearest))
            .unwrap_or_else(|| RgbaImage::from_pixel(WIDTH - 4, h - 4, Rgba([233, 211, 162, 255])));
        overlay(&mut panel, &paper, 2, 2);
        let pages = self.lines.len().div_ceil(self.rows);
        let heading = if pages > 1 {
            format!("{}  ({}/{})", self.title, self.page + 1, pages)
        } else {
            self.title.clone()
        };
        let mut draw = |font: &openmm_data::assets::Font, s: &str, x: i64, y: i64| {
            let (w, h, bytes) = font.render_text(s, [40, 20, 6, 255]);
            if let Some(bitmap) = RgbaImage::from_raw(w, h, bytes) {
                overlay(&mut panel, &bitmap, x, y);
            }
        };
        draw(
            title,
            &heading,
            (i64::from(WIDTH) - i64::from(title.measure(&heading))) / 2,
            MARGIN.into(),
        );
        let y = i64::from(MARGIN) + i64::from(title.height) + 6;
        for (i, line) in lines.iter().take(self.rows).enumerate() {
            draw(font, line, MARGIN.into(), y + i as i64 * i64::from(font.height));
        }
        overlay(canvas, &panel, 1, i64::from(super::HEIGHT - h) / 2);
    }
}

#[test]
#[ignore = "uses the installed bitmap fonts and scrolls"]
fn goblinwatch_scroll_fits_the_inventory_and_pages_without_consumption() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let fonts = GameFonts::load(&assets);
    let mut page = Reading::open(&assets, &fonts, 543).unwrap();
    assert!(Reading::open(&assets, &fonts, 489).is_none());
    assert!(page.lines.iter().any(|line| line.starts_with("P.")));
    let mut seen = 0;
    loop {
        let mut image = RgbaImage::new(super::WIDTH, super::HEIGHT);
        page.paint(&assets, &fonts, &mut image);
        assert!(image.pixels().any(|p| p.0 == [40, 20, 6, 255]));
        seen += (page.lines.len() - page.page * page.rows).min(page.rows);
        if !page.next() {
            break;
        }
    }
    assert_eq!(seen, page.lines.len());
}
