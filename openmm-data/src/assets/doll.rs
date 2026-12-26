//! MM6 0x412370 draws body, armor, and one of two arm poses from parallel tables.
use super::items::ItemInfo;
pub struct Doll {
    pub offhand: Vec<[i16; 2]>,
    pub bodies: Vec<[(String, [i16; 2]); 3]>,
    pub armor: Vec<[[i16; 2]; 3]>,
    pub rings: Vec<[i16; 2]>,
}
impl Doll {
    pub(super) fn read(exe: &[u8]) -> Option<Self> {
        let word = |i: usize| Some(i16::from_le_bytes(exe.get(i..i + 2)?.try_into().ok()?));
        let long = |i: usize| Some(u32::from_le_bytes(exe.get(i..i + 4)?.try_into().ok()?) as usize);
        let mut bodies = Vec::new();
        for face in 0..12 {
            let part = |names: usize, base: usize| {
                let ptr = long(names + face * 4)?.checked_sub(0x400000)?;
                let name = std::ffi::CStr::from_bytes_until_nul(exe.get(ptr..ptr + 16)?)
                    .ok()?
                    .to_str()
                    .ok()?;
                if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric()) {
                    return None;
                }
                Some((name.to_owned(), [word(base + face * 2)?, word(base + 24 + face * 2)?]))
            };
            bodies.push([
                part(0xc20a0, 0xbcea0)?,
                part(0xc2040, 0xbced0)?,
                part(0xc2070, 0xbcf00)?,
            ]);
        }
        let mut armor = Vec::new();
        for i in 0..13 {
            let point = |base: usize| Some([word(base + i * 2)?, word(base + 28 + i * 2)?]);
            armor.push([point(0xbcdf8)?, point(0xbce30)?, point(0xbce68)?]);
        }
        let rings = (0..6)
            .map(|i| Some([long(0xbcfe8 + i * 4)? as i16, long(0xbd000 + i * 4)? as i16]))
            .collect::<Option<_>>()?;
        let offhand = (0..23)
            .map(|i| Some([long(0xbcf30 + i * 4)? as i16, long(0xbcf8c + i * 4)? as i16]))
            .collect::<Option<_>>()?;
        Some(Self {
            bodies,
            armor,
            rings,
            offhand,
        })
    }
    pub fn armor_piece(&self, item: &ItemInfo, pose: usize) -> Option<(String, [i16; 2])> {
        let index = match item.id {
            406 | 421 => 9,
            407 | 422 => 12,
            id => usize::from(id.checked_sub(66)?),
        };
        let suffix = ["bod", "arm1", "arm2"].get(pose)?;
        let stem = match index {
            0..=4 => format!("lr{}", index + 1),
            5..=9 => format!("chn{}", index - 4),
            10..=12 => format!("pl{}", index - 9),
            _ => return None,
        };
        Some((format!("{stem}{suffix}"), self.armor[index][pose]))
    }
}
impl ItemInfo {
    pub fn doll_texture(&self) -> String {
        let name = self.pic_file.to_ascii_lowercase();
        match self.id {
            89..=93 => format!("helm{}", self.id - 88),
            _ if name.ends_with('a')
                && matches!(self.equip_stat.to_ascii_lowercase().as_str(), "helm" | "belt" | "cloak") =>
            {
                format!("{}b", &name[..name.len() - 1])
            }
            _ => name,
        }
    }
    pub fn two_handed(&self, shield: bool) -> bool {
        self.equip_stat.eq_ignore_ascii_case("weapon2")
            || (!shield && self.equip_stat.eq_ignore_ascii_case("weapon1or2"))
    }
}
