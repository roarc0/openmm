//! Map spell slots and monster missile names to DOBJLIST and DSFT records.
use super::{ObjectDesc, ObjectList};
use crate::{
    Assets,
    assets::dsft::{DSFT, DSFTFrame},
};

#[test]
#[ignore = "uses the installed spell table, object list and sprite archive"]
fn installed_spell_missile_and_impact_graphics() {
    let Some(a) = crate::assets::test_lod() else { return };
    let data = a.data();
    let table = &data.projectiles;
    assert_eq!(table.spell(32), Some(3090));
    assert_eq!(table.shard(3090).unwrap().id, 3092);
    assert_eq!(table.impact(3092), Some(3091));
    assert!(
        a.dsounds()
            .unwrap()
            .get_by_id(data.casting.ice_blast_sound().unwrap())
            .is_some()
    );
    assert_eq!(table.spell(6), Some(1050));
    assert_eq!(table.spell(11), Some(1100));
    assert_eq!(table.spell(100), Some(500));
    assert_eq!(table.blaster(), Some(590));
    assert_eq!(table.spell(0), None);
    let fb = table.get(1050).unwrap();
    assert_eq!((fb.speed, fb.lifetime, fb.radius), (4000, 768, 16));
    let group = fb.frames(&data.dsft);
    assert_eq!(group.len(), 6);
    assert_eq!(group[0].sprite_name().as_deref(), Some("proj03a"));
    assert_eq!(group[0].time_total, 6);
    assert_eq!(table.impact(1050), Some(1051));
    assert_eq!(table.impact(1100), Some(1110));
    assert_eq!(table.impact(500), None);
    assert_eq!(table.get(500).unwrap().impact_sound(), Some(28));
    assert_eq!(fb.impact_sound(), None);
    assert!(a.dsounds().unwrap().get_by_id(28).is_some());
    for id in [
        500, 510, 520, 530, 540, 550, 560, 570, 580, 590, 811, 812, 813, 814, 1010, 1030, 1050, 1051, 3010, 4050,
    ] {
        let obj = table.get(id).unwrap();
        assert!(!obj.frames(&data.dsft).is_empty());
        for frame in obj.frames(&data.dsft) {
            for incoming in [true, false] {
                let name = frame.projectile_sprite(incoming).unwrap();
                assert!(
                    a.lod().sprite_with_palette(&name, frame.palette_id as u16).is_some(),
                    "{id} {name}"
                );
            }
        }
    }
}

pub struct Projectiles {
    list: ObjectList,
    spells: Vec<i16>,
}
impl Projectiles {
    /// 0x422758 and 0x4051e6 look up a 16-bit object ID at a four-byte stride.
    pub(crate) fn load(a: &Assets, exe: &[u8]) -> Self {
        const START: usize = 0xbdbd4;
        let spells = exe
            .get(START..START + 103 * 4)
            .unwrap_or_default()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| i16::from_le_bytes([p[0], p[1]]))
            .collect();
        Self {
            list: ObjectList::load(a).unwrap_or_else(|_| ObjectList { objects: vec![] }),
            spells,
        }
    }
    pub fn spell(&self, id: u16) -> Option<i16> {
        let obj = self.get(*self.spells.get(usize::from(id))?)?;
        (obj.speed > 0 && obj.sft_index > 0).then_some(obj.id)
    }
    pub fn blaster(&self) -> Option<i16> {
        self.spell(102)
    }
    pub fn arrow(&self) -> Option<i16> {
        self.spell(100)
    }
    /// The second word in a saved object indexes DOBJLIST, independently of sprite ID.
    pub fn descriptor_index(&self, id: i16) -> Option<u16> {
        self.list.objects.iter().position(|row| row.id == id)?.try_into().ok()
    }
    pub fn get(&self, id: i16) -> Option<&ObjectDesc> {
        self.list.get_by_id(id)
    }
    /// 45CAA6 advances Ice Blast by two descriptor IDs. The shard
    /// impact at 45CB71 steps back one ID to the explosion.
    pub fn shard(&self, id: i16) -> Option<&ObjectDesc> {
        if id != self.spell(32)? {
            return None;
        }
        self.get(id.checked_add(2)?)
            .filter(|obj| obj.name.eq_ignore_ascii_case("shard"))
    }
    /// Instant attacks use the explosion directly. Inferno has no launch art,
    /// and the installed Prismatic Light sprites are one slot above its spell row.
    pub fn area_burst(&self, spell: u16) -> Option<i16> {
        let id = match spell {
            84 => 8070,
            7 | 10 | 96 => *self.spells.get(usize::from(spell))?,
            _ => return None,
        };
        self.impact(id)
    }

    pub fn impact(&self, id: i16) -> Option<i16> {
        // Incinerate has its own explosion ID in the next decade.
        let obj = self.get(match id {
            1100 => 1110,
            3092 => 3091,
            _ => id.checked_add(1)?,
        })?;
        obj.name.eq_ignore_ascii_case("explosion").then_some(obj.id)
    }
}
impl ObjectDesc {
    /// 0x4321da plays DSOUNDS 28 for arrows, Flame Arrow and Magic Arrow.
    pub fn impact_sound(&self) -> Option<u32> {
        matches!(self.id, 500 | 1010 | 4010).then_some(28)
    }
    pub fn frames<'a>(&self, sft: &'a DSFT) -> &'a [DSFTFrame] {
        let Some(frames) = usize::try_from(self.sft_index).ok().and_then(|i| sft.frames.get(i..)) else {
            return &[];
        };
        let count = frames.iter().position(|f| !f.is_not_group_end()).map_or(0, |i| i + 1);
        &frames[..count]
    }
    pub fn seconds(&self) -> f32 {
        f32::from(self.lifetime) / 128.
    }
}
impl DSFTFrame {
    pub fn projectile_sprite(&self, incoming: bool) -> Option<String> {
        let mut name = self.sprite_name()?;
        if !self.is_image1() {
            name.push(if incoming { '0' } else { '4' });
        }
        Some(name)
    }
    pub fn projectile_scale(&self) -> f32 {
        if self.scale > 0 { self.scale as f32 / 65536. } else { 1. }
    }
}
