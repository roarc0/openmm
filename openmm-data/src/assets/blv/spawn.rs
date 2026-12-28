//! MM6 indoor monster placement. The sector and floor tests use different
//! polygon edges. Neither uses the walking controller's step allowance.
use super::{Blv, BlvFace};

impl Blv {
    // 0x48C3D0 returns a unique match even above the query. In stacked
    // rooms it chooses the closest floor at or below the requested Z.
    pub fn spawn_sector(&self, [x, y, z]: [i32; 3]) -> Option<u16> {
        let mut single = None;
        let mut below = None;
        let mut count = 0;
        for face in &self.faces {
            if !self.contains_spawn(face, x, y, false) {
                continue;
            }
            let height = self.spawn_height(face, x, y)?;
            single = Some(face.sector_id);
            count += 1;
            if height <= z && below.is_none_or(|(h, _)| height > h) {
                below = Some((height, face.sector_id));
            }
        }
        if count == 1 { single } else { below.map(|(_, id)| id) }
    }

    /// 0x455E1B and 0x45E289. Prefer the highest floor no more than
    /// five units above the marker. If all are higher, use the lowest.
    pub fn spawn_floor(&self, center: [i32; 3], point: [i32; 3]) -> Option<i32> {
        let [x, y, z] = point;
        let sector = self.spawn_sector(center)?;
        if sector == 0 || self.spawn_sector(point) != Some(sector) {
            return None;
        }
        let floor = self
            .faces
            .iter()
            .filter(|f| f.sector_id == sector && self.contains_spawn(f, x, y, true))
            .filter_map(|f| self.spawn_height(f, x, y))
            .min_by_key(|&h| (h > z.saturating_add(5), h.abs_diff(z.saturating_add(5))))?;
        (floor.abs_diff(center[2]) <= 1024).then_some(floor)
    }

    // 0x45DF5E shifts each product separately on slopes.
    fn spawn_height(&self, face: &BlvFace, x: i32, y: i32) -> Option<i32> {
        if face.polygon_type == 3 {
            return Some(i32::from(self.vertices.get(usize::from(*face.vertex_ids.first()?))?.z));
        }
        let [a, b, c] = face.z_calc;
        let product = |v: i32, factor: i32| (i64::from(v) * i64::from(factor)) >> 16;
        i32::try_from(product(x, a) + product(y, b) + i64::from(c >> 16)).ok()
    }

    fn contains_spawn(&self, f: &BlvFace, x: i32, y: i32, floor: bool) -> bool {
        if !matches!(f.polygon_type, 3 | 4)
            || f.vertex_ids.len() < 3
            || x < i32::from(f.bbox_min[0])
            || x > i32::from(f.bbox_max[0])
            || y < i32::from(f.bbox_min[1])
            || y > i32::from(f.bbox_max[1])
        {
            return false;
        }
        // 0x45DDC1 emits two points per edge, the displaced start
        // followed by the unmodified next vertex, then closes the loop.
        let count = f.vertex_ids.len() * if floor { 2 } else { 1 };
        let vertex = |step: usize| {
            let i = if floor {
                step.div_ceil(2) % f.vertex_ids.len()
            } else {
                step
            };
            let v = self.vertices.get(usize::from(f.vertex_ids[i]))?;
            let [dx, dy] = if floor && step % 2 == 0 {
                f.floor_offsets.get(i).copied().unwrap_or_default()
            } else {
                [0, 0]
            };
            Some((i64::from(v.x.wrapping_add(dx)), i64::from(v.y.wrapping_add(dy))))
        };
        let Some(mut a) = vertex(count - 1) else {
            return false;
        };
        let (x, y) = (i64::from(x), i64::from(y));
        let mut hits = 0;
        for i in 0..count {
            let Some(b) = vertex(i) else {
                return false;
            };
            if (a.1 >= y) != (b.1 >= y) {
                // 0x48C5CF uses slope from the left endpoint, while
                // 0x45DF0F computes a fraction along the displaced edge.
                let (l, r) = if floor || a.0 < b.0 { (a, b) } else { (b, a) };
                let dx = r.0 - l.0;
                let dy = r.1 - l.1;
                let delta = if floor {
                    (((y - l.1) << 16) / dy) * dx
                } else {
                    ((dx << 16) / dy) * (y - l.1)
                };
                let edge = l.0 + (delta >> 16);
                if (l.0 >= x && r.0 >= x) || if floor { edge >= x } else { edge > x } {
                    hits += 1;
                }
            }
            a = b;
        }
        hits == 1
    }
}

#[test]
fn indoor_spawn_checks_sector_and_support() {
    use super::BlvVertex;
    let mut blv = Blv::default();
    for (x, z, sector) in [(0, 0, 1), (64, 0, 2), (128, -1024, 1), (192, -1025, 1)] {
        let start = blv.vertices.len() as u16;
        for (x, y) in [(x - 24, -24), (x + 24, -24), (x, 24)] {
            blv.vertices.push(BlvVertex { x, y, z });
        }
        blv.faces.push(BlvFace {
            polygon_type: 3,
            sector_id: sector,
            vertex_ids: vec![start, start + 1, start + 2],
            bbox_min: [x - 24, -24, z],
            bbox_max: [x + 24, 24, z],
            ..Default::default()
        });
    }
    let valid = |x| blv.spawn_floor([0; 3], [x, 0, 0]);
    assert_eq!(valid(0), Some(0));
    assert_eq!(valid(64), None);
    assert_eq!(valid(128), Some(-1024));
    assert_eq!(valid(192), None);
    assert_eq!(valid(320), None);
    blv.faces[0].polygon_type = 4;
    blv.faces[0].z_calc = [-32768, 32768, -1];
    assert_eq!(blv.spawn_floor([0; 3], [1, 1, 0]), Some(-2));
}
