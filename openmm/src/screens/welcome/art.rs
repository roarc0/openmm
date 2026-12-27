use image::{Rgba, RgbaImage};

// A small cabochon with a brass lip and the title menu's warm left-hand light.
pub(crate) fn menu_button(state: &str) -> RgbaImage {
    let light = match state {
        "hover" => 1.4,
        "pressed" => 0.67,
        _ => 1.,
    };
    RgbaImage::from_fn(164, 46, |x, y| {
        let u = (x as f32 - 81.5) / 80.;
        let v = (y as f32 - 21.) / 20.;
        let r = u * u + v * v;
        if r > 1. {
            return Rgba([14, 4, 1, if u * u + (v - 0.13).powi(2) <= 1.02 { 185 } else { 0 }]);
        }
        let glint = (-15. * ((u + 0.69).powi(2) + (v + 0.42).powi(2))).exp();
        let shade = (0.62 - 0.38 * u - 0.27 * v + glint).max(0.18);
        let (rgb, brightness) = if r > 0.97 || (0.76..0.81).contains(&r) {
            ([53., 22., 9.], shade)
        } else if r >= 0.81 {
            ([255., 197., 104.], if r > 0.89 { shade } else { 1.1 - shade * 0.55 })
        } else {
            ([122., 39., 27.], 0.34 + 0.77 * r + glint)
        };
        let [a, b, c] = rgb.map(|channel| (channel * brightness * light + 110. * glint) as u8);
        Rgba([a, b, c, 255])
    })
}
