//! Follow the street to Buford T. Allman and the bridge to the Abandoned Temple.
//! Engine X/Z coordinates. The final ray in each direction must hit the door.
use super::{
    walk::{HALL, walk},
    *,
};

const STREET: [Vec2; 2] = [Vec2::new(-10400., 6536.), Vec2::new(-10400., 5890.)];
const BUFORD: Vec2 = Vec2::new(-7014., 5890.);
const BRIDGE_ROAD: [Vec2; 6] = [
    Vec2::new(-13840., 5890.),
    Vec2::new(-13840., 4720.),
    Vec2::new(-17400., 4720.),
    Vec2::new(-18432., 3072.),
    Vec2::new(-19968., 1536.),
    Vec2::new(-21468., 1050.),
];
// D02 event 50 deposits the party beneath the porch.
const PORCH: Vec2 = Vec2::new(-21468., 263.);

pub(super) fn to_buford(w: &mut World) -> u16 {
    walk(w, HALL, STREET.into_iter().chain([BUFORD]), Vec3::NEG_Z, 65)
}

pub(super) fn to_temple(w: &mut World) -> u16 {
    walk(w, BUFORD, BRIDGE_ROAD.into_iter().chain([PORCH]), Vec3::NEG_Z, 102)
}

pub(super) fn return_to_buford(w: &mut World) -> u16 {
    walk(w, PORCH, BRIDGE_ROAD.into_iter().rev().chain([BUFORD]), Vec3::NEG_Z, 65)
}

pub(super) fn to_hall(w: &mut World) -> u16 {
    walk(w, BUFORD, STREET.into_iter().rev().chain([HALL]), Vec3::NEG_X, 28)
}
