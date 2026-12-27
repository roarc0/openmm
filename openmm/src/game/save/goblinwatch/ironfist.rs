//! Recorded coach and temple approaches in engine X/Z coordinates.
use super::{
    walk::{HALL, STREET, walk},
    *,
};

const STABLE: Vec2 = Vec2::new(-10232., 9472.);
const STREET_END: Vec2 = Vec2::new(-9728., 9472.);

pub(super) fn outbound(w: &mut World) -> u16 {
    walk(
        w,
        HALL,
        STREET.into_iter().rev().chain([STREET_END, STABLE]),
        Vec3::NEG_X,
        15,
    )
}

pub(super) fn home(w: &mut World) -> u16 {
    walk(
        w,
        vec2(-10464., 9386.),
        [STREET_END].into_iter().chain(STREET).chain([HALL]),
        Vec3::NEG_X,
        28,
    )
}

// Follow the eastern road around the steep ridge before turning west.
const ROAD: [(i32, i32); 15] = [
    (14208, -2176),
    (14848, -1408),
    (14848, 768),
    (14208, 1408),
    (14208, 5632),
    (14464, 5888),
    (14464, 6912),
    (13568, 7808),
    (13056, 7808),
    (12544, 8320),
    (12032, 8448),
    (10112, 8448),
    (9472, 7936),
    (5504, 7936),
    (4992, 8064),
];
fn road() -> impl DoubleEndedIterator<Item = Vec2> {
    ROAD.into_iter().map(|(x, z)| vec2(x as f32, z as f32))
}

pub(super) fn to_temple(w: &mut World) -> u16 {
    walk(
        w,
        vec2(14317., -2696.),
        road().chain([vec2(4888., 7860.)]),
        Vec3::NEG_Z,
        94,
    )
}

pub(super) fn to_coach(w: &mut World) -> u16 {
    walk(
        w,
        vec2(4885., 7698.),
        road().rev().chain([vec2(14150., -2696.)]),
        Vec3::X,
        8,
    )
}
