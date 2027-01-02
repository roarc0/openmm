//! Map-independent MM6 UI tables, read once from the installed game.
use crate::Assets;
pub mod hud;

#[test]
#[ignore = "requires MM6.exe and icons.lod"]
fn installed_reactions_and_spell_layout() {
    let Some(assets) = crate::assets::test_lod() else {
        return;
    };
    let ui = &assets.data().interface;
    assert_eq!(ui.reaction(3, 0), (Some(9), Some(25)));
    assert_eq!(ui.reaction(5, 0), (Some(12), Some(41)));
    assert_eq!(ui.reaction(5, 3), (Some(43), Some(42)));
    assert_eq!(ui.frame(25, 0), Some(25));
    assert_eq!(ui.frame(25, 4), Some(26));
    assert_eq!(ui.frame(25, 16), None);
    // Distinguish frame images from group IDs and reaction IDs.
    let mut referenced = std::collections::BTreeSet::new();
    for group in 0..=u8::MAX {
        let mut tick = 0;
        while let Some(frame) = ui.frame(group, tick) {
            referenced.insert(frame);
            tick += 1;
        }
    }
    assert_eq!((1..=53).filter(|id| !referenced.contains(id)).collect::<Vec<_>>(), [9]);
    let fire = &ui.schools[0];
    assert_eq!(fire.prefix, "fire");
    assert_eq!(fire.icons[1], (198, 32));
    assert_eq!(ui.schools.len(), 9);
    assert_eq!(ui.reaction(20, 0), (Some(24), Some(25)));
    assert_eq!(ui.reaction(21, 1), (Some(20), Some(27)));
    let art = ui.doll.as_ref().unwrap();
    assert_eq!(art.bodies[0][0], ("mlabod".to_string(), [495, 52]));
    assert_eq!(art.armor[0][0], [534, 98]);
    assert_eq!(art.offhand[11], [596, 28]);
    assert_eq!(art.rings[5], [584, 250]);
}

#[derive(Default)]
pub struct Interface {
    pub hits: super::doverlay::HitOverlays,
    pub hud: Vec<std::sync::Arc<hud::Animation>>,
    pub(super) variants: Vec<u8>,
    pub(super) priority: Vec<u8>,
    pub doll: Option<super::doll::Doll>,
    reactions: Vec<[u8; 8]>,
    frames: Vec<[u16; 5]>,
    pub schools: Vec<School>,
}
pub struct School {
    pub prefix: String,
    pub icons: [(u16, u16); 12],
    pub labels: [(u16, u16); 12],
}
impl Interface {
    pub(super) fn load(assets: &Assets, exe: &[u8], dsft: &super::dsft::DSFT) -> Self {
        let hits = super::doverlay::HitOverlays::load(assets, exe);
        let mut table = Self {
            variants: exe.get(0xc20d0..0xc22f0).unwrap_or_default().to_vec(),
            priority: exe
                .get(0xc276c..0xc276c + 17 * 4)
                .unwrap_or_default()
                .as_chunks::<4>()
                .0
                .iter()
                .map(|row| row[0])
                .filter(|i| *i < 17)
                .collect(),
            hud: hud::load(assets, dsft, &hits.art),
            hits,
            doll: super::doll::Doll::read(exe),
            ..Self::default()
        };
        if let Ok(data) = assets.get_decompressed("icons/dpft.bin")
            && data.len() >= 4
        {
            let count = u32::from_le_bytes(data[..4].try_into().unwrap()) as usize;
            table.frames = data[4..]
                .as_chunks::<10>()
                .0
                .iter()
                .take(count)
                .map(|row| std::array::from_fn(|i| u16::from_le_bytes([row[2 * i], row[2 * i + 1]])))
                .collect();
        }
        const REACTIONS: usize = 0xc22f0;
        if let Some(rows) = exe.get(REACTIONS..REACTIONS + 103 * 8)
            && rows[24..28] == [9, 0, 0, 25]
        {
            table.reactions = rows.as_chunks::<8>().0.to_vec();
        }
        table.schools = (0..9)
            .map(|i| School::read(exe, i))
            .collect::<Option<_>>()
            .unwrap_or_default();
        table
    }

    /// 0x488ca0 chooses independent voice and PFT group variants.
    pub fn reaction(&self, id: u8, seed: usize) -> (Option<u8>, Option<u8>) {
        let Some(row) = self.reactions.get(usize::from(id)) else {
            return (None, None);
        };
        fn choose(list: &[u8], seed: usize) -> Option<u8> {
            let mut candidates = list.iter().copied().filter(|v| *v != 0);
            let n = candidates.clone().count();
            candidates.nth(seed % n.max(1))
        }
        (choose(&row[..2], seed), choose(&row[3..], seed / 2))
    }

    /// DPFT entries count 1/16-second ticks. A group can repeat a frame.
    pub fn frame(&self, group: u8, mut tick: u32) -> Option<u8> {
        let start = self
            .frames
            .iter()
            .position(|row| row[0] == u16::from(group) && row[4] & 4 != 0)?;
        for row in &self.frames[start..] {
            let duration = u32::from(row[2]);
            if tick < duration {
                return u8::try_from(row[1]).ok();
            }
            if row[4] & 1 == 0 {
                break;
            }
            tick -= duration;
        }
        None
    }
}
impl School {
    fn read(exe: &[u8], i: usize) -> Option<Self> {
        let word = |offset: usize| Some(u32::from_le_bytes(exe.get(offset..offset + 4)?.try_into().ok()?) as usize);
        let name = word(0xbc3d8 + i * 4)?.checked_sub(0x400000)?;
        let prefix = std::ffi::CStr::from_bytes_until_nul(exe.get(name..name + 8)?)
            .ok()?
            .to_str()
            .ok()?;
        if !prefix.chars().all(|c| c.is_ascii_alphabetic()) || prefix.is_empty() {
            return None;
        }
        let positions = |base: usize| -> Option<[(u16, u16); 12]> {
            let mut points = [(0, 0); 12];
            for (slot, p) in points.iter_mut().enumerate() {
                let at = base + (12 * i + slot) * 4;
                let x = word(at)?;
                let y = word(at + 432)?;
                if x >= 640 || y >= 480 {
                    return None;
                }
                *p = (x as u16, y as u16);
            }
            Some(points)
        };
        Some(Self {
            prefix: prefix.into(),
            icons: positions(0xbc75c)?,
            labels: positions(0xbc3fc)?,
        })
    }
}
