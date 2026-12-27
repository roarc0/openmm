use bevy::prelude::*;

use crate::mm6::game::events::MapEvents;
use crate::mm6::game::sprites::loading::AlphaMask;

/// Use authored metadata. Action operands (chest slots, filenames and
/// teleport sentinel "0") can belong to branches that never execute.
pub fn resolve_event_name_from_evt(
    event_id: u16,
    evt: &openmm_data::EvtFile,
    houses: Option<&openmm_data::TwoDEvents>,
) -> Option<String> {
    use openmm_data::evt::GameEvent;
    let steps = evt.events.get(&event_id)?;
    let hint = steps.iter().find_map(|s| match &s.event {
        GameEvent::Hint { str_id, text } => Some((*str_id, text)),
        _ => None,
    });

    // A house face can include SpeakInHouse after Exit purely for identification.
    // With multiple destinations use the one identified by the hint (OUTC2 19),
    // or keep the explicit label (Hive 60) instead of guessing the first branch.
    let mut ids = steps.iter().filter_map(|s| match s.event {
        GameEvent::SpeakInHouse { house_id } => Some(house_id),
        _ => None,
    });
    if let Some(first) = ids.clone().next() {
        let id = if ids.clone().all(|id| id == first) {
            first
        } else {
            // The hint only stores the low byte, e.g. OUTC3 68 pairs 96 with 352.
            let (selector, text) = hint?;
            let Some(id) = ids.find(|&id| id as u8 == selector) else {
                return (!text.trim().is_empty()).then(|| text.clone());
            };
            id
        };
        return houses?
            .houses
            .get(&id)
            .map(|h| h.name.clone())
            .filter(|name| !name.trim().is_empty());
    }
    steps.iter().find_map(|s| match &s.event {
        GameEvent::Hint { text, .. } | GameEvent::LocationName { text, .. } if !text.trim().is_empty() => {
            Some(text.clone())
        }
        _ => None,
    })
}

pub fn resolve_event_name(event_id: u16, events: Option<&MapEvents>) -> Option<String> {
    let events = events?;
    resolve_event_name_from_evt(event_id, events.evt.as_ref()?, events.houses.as_deref())
}

impl super::DecorationInfo {
    pub(crate) fn interaction_label(&self, events: Option<&MapEvents>) -> Option<String> {
        if self.hidden {
            return None;
        }
        let label = match self.global_event {
            Some(id) => events.and_then(|e| resolve_event_name_from_evt(id, e.global.as_ref()?, e.houses.as_deref())),
            None => resolve_event_name(self.event_id, events),
        };
        label.or_else(|| self.display_name.clone())
    }
}

/// Ray-plane intersection. Returns distance `t` along ray if hit (positive = in front).
pub fn ray_plane_intersect(origin: Vec3, dir: Vec3, normal: Vec3, plane_dist: f32) -> Option<f32> {
    let denom = normal.dot(dir);
    if denom.abs() < 1e-6 {
        return None;
    }
    let t = (plane_dist - normal.dot(origin)) / denom;
    if t > 0.0 { Some(t) } else { None }
}

/// Test if a 3D point lies inside a convex/concave polygon using winding number.
/// All points assumed coplanar. Projects to the best 2D plane based on normal.
pub fn point_in_polygon(point: Vec3, vertices: &[Vec3], normal: Vec3) -> bool {
    if vertices.len() < 3 {
        return false;
    }
    let abs_n = normal.abs();
    let (ax1, ax2) = if abs_n.x >= abs_n.y && abs_n.x >= abs_n.z {
        (1usize, 2usize)
    } else if abs_n.y >= abs_n.z {
        (0, 2)
    } else {
        (0, 1)
    };
    let get = |v: Vec3, axis: usize| -> f32 {
        match axis {
            0 => v.x,
            1 => v.y,
            _ => v.z,
        }
    };
    let px = get(point, ax1);
    let py = get(point, ax2);
    let mut winding = 0i32;
    let n = vertices.len();
    for i in 0..n {
        let v1 = vertices[i];
        let v2 = vertices[(i + 1) % n];
        let y1 = get(v1, ax2);
        let y2 = get(v2, ax2);
        if y1 <= py {
            if y2 > py {
                let x1 = get(v1, ax1);
                let x2 = get(v2, ax1);
                if (x2 - x1) * (py - y1) - (px - x1) * (y2 - y1) > 0.0 {
                    winding += 1;
                }
            }
        } else if y2 <= py {
            let x1 = get(v1, ax1);
            let x2 = get(v2, ax1);
            if (x2 - x1) * (py - y1) - (px - x1) * (y2 - y1) < 0.0 {
                winding -= 1;
            }
        }
    }
    winding != 0
}

/// Test whether the camera forward ray hits a billboard sprite at pixel level.
///
/// - `center`: world-space center of the billboard (from `GlobalTransform::translation`)
/// - `rotation`: the billboard's current Y-axis rotation (from `Transform::rotation`)
/// - `half_w`, `half_h`: half the sprite's world-space width and height
/// - `mask`: optional alpha mask; if `None`, the full quad counts as opaque
///
/// Returns the ray distance `t` if the ray hits an opaque pixel, or `None` on miss.
pub fn billboard_hit_test(
    ray_origin: Vec3,
    ray_dir: Vec3,
    center: Vec3,
    rotation: bevy::math::Quat,
    half_w: f32,
    half_h: f32,
    mask: Option<&AlphaMask>,
) -> Option<f32> {
    // Billboard plane normal = direction the sprite faces (rotation * +Z)
    let normal = rotation * Vec3::Z;
    let plane_dist = normal.dot(center);

    let t = ray_plane_intersect(ray_origin, ray_dir, normal, plane_dist)?;

    let hit = ray_origin + ray_dir * t;
    let delta = hit - center;

    // Project onto billboard local axes
    let right = rotation * Vec3::X;
    let local_x = delta.dot(right); // horizontal, ±half_w
    let local_y = delta.y; // vertical, ±half_h (billboards stay upright)

    if local_x.abs() > half_w || local_y.abs() > half_h {
        return None; // Outside quad bounds
    }

    // UV: u in [0,1] left-to-right, v in [0,1] top-to-bottom
    let u = local_x / (half_w * 2.0) + 0.5;
    let v = 0.5 - local_y / (half_h * 2.0);

    if let Some(mask) = mask
        && !mask.test(u, v)
    {
        return None; // Transparent pixel
    }

    Some(t)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ray_plane_hit() {
        let t = ray_plane_intersect(Vec3::new(0.0, 5.0, 0.0), Vec3::NEG_Y, Vec3::Y, 0.0);
        assert!((t.unwrap() - 5.0).abs() < 1e-4);
    }

    #[test]
    fn ray_plane_parallel_miss() {
        let t = ray_plane_intersect(Vec3::new(0.0, 1.0, 0.0), Vec3::X, Vec3::Y, 0.0);
        assert!(t.is_none());
    }

    #[test]
    fn ray_plane_behind_miss() {
        let t = ray_plane_intersect(Vec3::new(0.0, -1.0, 0.0), Vec3::NEG_Y, Vec3::Y, 0.0);
        assert!(t.is_none());
    }

    #[test]
    fn resolve_event_name_skips_status_before_hint() {
        use openmm_data::evt::{EvtFile, EvtStep, GameEvent};
        use std::collections::HashMap;
        let mut events: HashMap<u16, Vec<EvtStep>> = HashMap::new();
        events.insert(
            1,
            vec![
                EvtStep {
                    step: 0,
                    event: GameEvent::StatusText {
                        str_id: 0,
                        text: "status".into(),
                    },
                },
                EvtStep {
                    step: 1,
                    event: GameEvent::Hint {
                        str_id: 0,
                        text: "hint".into(),
                    },
                },
            ],
        );
        let evt = EvtFile { events };
        assert_eq!(resolve_event_name_from_evt(1, &evt, None), Some("hint".to_string()));
    }

    #[test]
    fn resolve_event_name_hint_only() {
        use openmm_data::evt::{EvtFile, EvtStep, GameEvent};
        use std::collections::HashMap;
        let mut events: HashMap<u16, Vec<EvtStep>> = HashMap::new();
        events.insert(
            2,
            vec![EvtStep {
                step: 0,
                event: GameEvent::Hint {
                    str_id: 0,
                    text: "hint".into(),
                },
            }],
        );
        let evt = EvtFile { events };
        assert_eq!(resolve_event_name_from_evt(2, &evt, None), Some("hint".to_string()));
    }

    #[test]
    fn resolve_event_name_empty_hint_does_not_expose_status() {
        use openmm_data::evt::{EvtFile, EvtStep, GameEvent};
        use std::collections::HashMap;
        let mut events: HashMap<u16, Vec<EvtStep>> = HashMap::new();
        events.insert(
            3,
            vec![
                EvtStep {
                    step: 0,
                    event: GameEvent::Hint {
                        str_id: 0,
                        text: "".into(),
                    },
                },
                EvtStep {
                    step: 1,
                    event: GameEvent::StatusText {
                        str_id: 0,
                        text: "real".into(),
                    },
                },
            ],
        );
        let evt = EvtFile { events };
        assert_eq!(resolve_event_name_from_evt(3, &evt, None), None);
    }

    #[test]
    fn billboard_hit_center() {
        // Billboard at origin, facing -Z (towards camera at +Z)
        // Camera ray from (0,0,10) going -Z
        let origin = Vec3::new(0.0, 0.0, 10.0);
        let dir = Vec3::NEG_Z;
        let center = Vec3::ZERO;
        let rotation = bevy::math::Quat::IDENTITY; // faces -Z
        let t = billboard_hit_test(origin, dir, center, rotation, 50.0, 50.0, None);
        assert!(t.is_some());
        assert!((t.unwrap() - 10.0).abs() < 0.1);
    }

    #[test]
    fn billboard_hit_miss_too_far_right() {
        let origin = Vec3::new(0.0, 0.0, 10.0);
        let dir = Vec3::NEG_Z;
        let center = Vec3::new(200.0, 0.0, 0.0); // billboard 200 units to the right
        let t = billboard_hit_test(origin, dir, center, bevy::math::Quat::IDENTITY, 50.0, 50.0, None);
        assert!(t.is_none());
    }

    #[test]
    fn billboard_hit_transparent_pixel_misses() {
        use crate::mm6::game::sprites::loading::AlphaMask;
        // 2x2 mask — only bottom-left pixel is opaque
        let mask = AlphaMask::new(2, 2, vec![true, false, false, false]);
        // Ray hits top-right corner: u~0.75, v~0.25 → transparent
        let origin = Vec3::new(25.0, 25.0, 10.0); // offset right and up from center
        let dir = Vec3::NEG_Z;
        let center = Vec3::ZERO;
        let t = billboard_hit_test(origin, dir, center, bevy::math::Quat::IDENTITY, 50.0, 50.0, Some(&mask));
        assert!(t.is_none());
    }

    #[test]
    fn billboard_hit_opaque_pixel_hits() {
        use crate::mm6::game::sprites::loading::AlphaMask;
        // 2x2 mask — only top-left pixel is opaque (index 0: u<0.5, v<0.5)
        let mask = AlphaMask::new(2, 2, vec![true, false, false, false]);
        // Ray hits top-left: local_x = -25, local_y = 25 → u=0.25, v=0.25
        let origin = Vec3::new(-25.0, 25.0, 10.0);
        let dir = Vec3::NEG_Z;
        let center = Vec3::ZERO;
        let t = billboard_hit_test(origin, dir, center, bevy::math::Quat::IDENTITY, 50.0, 50.0, Some(&mask));
        assert!(t.is_some());
    }

    #[test]
    fn point_in_square_polygon() {
        let verts = vec![
            Vec3::new(-1.0, 0.0, -1.0),
            Vec3::new(1.0, 0.0, -1.0),
            Vec3::new(1.0, 0.0, 1.0),
            Vec3::new(-1.0, 0.0, 1.0),
        ];
        assert!(point_in_polygon(Vec3::new(0.0, 0.0, 0.0), &verts, Vec3::Y));
        assert!(!point_in_polygon(Vec3::new(2.0, 0.0, 0.0), &verts, Vec3::Y));
    }
}
