//! Visible portion of each party member's two portrait meters.
use super::REF_H;
use bevy::prelude::*;

#[test]
fn portrait_meter_boundaries_use_native_pixel_bands() {
    use MeterBand::*;
    assert_eq!(meter_fill(0, 100, 78, true), (Low, 0));
    assert_eq!(meter_fill(25, 100, 78, true), (Low, 19));
    assert_eq!(meter_fill(50, 100, 78, true), (Middle, 40));
    assert_eq!(meter_fill(75, 100, 78, true), (Full, 59));
    assert_eq!(meter_fill(120, 100, 78, true), (Full, 78));
    assert_eq!(meter_fill(0, 0, 78, false), (Full, 0));
    assert_eq!(meter_fill(25, 100, 78, false), (Full, 19));
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MeterBand {
    Full,
    Middle,
    Low,
}

/// MM6 0x417df0. The life meter uses three different bitmaps. Each
/// interval has its own pixel range. Mana uses one linear strip.
fn meter_fill(value: i16, maximum: i16, height: u16, health: bool) -> (MeterBand, u16) {
    let fraction = if maximum > 0 {
        (f32::from(value) / f32::from(maximum)).clamp(0., 1.)
    } else {
        0.
    };
    if !health {
        return (MeterBand::Full, (fraction * f32::from(height)) as u16);
    }
    let (band, pixels) = if fraction > 0.5 {
        (MeterBand::Full, 40. + (fraction - 0.5) * 2. * 38.)
    } else if fraction > 0.25 {
        (MeterBand::Middle, 19. + (fraction - 0.25) * 4. * 21.)
    } else {
        (MeterBand::Low, fraction * 4. * 19.)
    };
    (band, (pixels * f32::from(height) / 78.) as u16)
}

#[derive(Component)]
pub(super) struct PortraitMeter {
    pub member: usize,
    pub health: bool,
    pub bottom: f32,
    pub height: u16,
    pub textures: [Handle<Image>; 3],
}

pub(super) fn update(
    party: Res<crate::mm6::game::player::party::Party>,
    images: Res<Assets<Image>>,
    mut bars: Query<(&PortraitMeter, &mut ImageNode, &mut Node, &mut Visibility)>,
) {
    for (bar, mut image, mut node, mut visibility) in &mut bars {
        if !party.is_changed() && !image.is_added() {
            continue;
        }
        let Some(member) = party.members.get(bar.member) else {
            continue;
        };
        let (value, maximum) = if bar.health {
            (member.hp, member.max_hp)
        } else {
            (member.sp, member.max_sp)
        };
        let (band, pixels) = meter_fill(value, maximum, bar.height, bar.health);
        if pixels == 0 {
            *visibility = Visibility::Hidden;
            continue;
        }
        let texture = &bar.textures[band as usize];
        let Some(source) = images.get(texture) else {
            continue;
        };
        let height = f32::from(pixels);
        let size = source.size_f32();
        image.image = texture.clone();
        image.rect = Some(Rect::from_corners(Vec2::ZERO, Vec2::new(size.x, height.min(size.y))));
        node.height = Val::Percent(height / REF_H * 100.);
        node.top = Val::Percent((bar.bottom - height) / REF_H * 100.);
        *visibility = Visibility::Inherited;
    }
}
