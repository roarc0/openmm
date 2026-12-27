//! MM6 condition masks keep the original shading and transparent edges.
use bevy::prelude::Color;
use image::RgbaImage;

fn mask(identified: bool, broken: bool) -> [u8; 3] {
    if broken {
        [255, 0, 0]
    } else if !identified {
        [0, 255, 0]
    } else {
        [255; 3]
    }
}

pub(super) fn color(identified: bool, broken: bool) -> Color {
    let [r, g, b] = mask(identified, broken);
    Color::srgb_u8(r, g, b)
}

pub(super) fn apply(image: &mut RgbaImage, identified: bool, broken: bool) {
    let [r, g, b] = mask(identified, broken);
    if identified && !broken {
        return;
    }
    for pixel in image.pixels_mut() {
        pixel[0] &= r;
        pixel[1] &= g;
        pixel[2] &= b;
    }
}

#[test]
fn broken_overrides_unknown_and_preserves_alpha() {
    for (known, broken, expected) in [
        (false, true, [91, 0, 0, 127]),
        (true, true, [91, 0, 0, 127]),
        (false, false, [0, 72, 0, 127]),
        (true, false, [91, 72, 53, 127]),
    ] {
        let mut icon = RgbaImage::from_pixel(1, 1, image::Rgba([91, 72, 53, 127]));
        apply(&mut icon, known, broken);
        assert_eq!(icon.get_pixel(0, 0).0, expected);
    }
}
