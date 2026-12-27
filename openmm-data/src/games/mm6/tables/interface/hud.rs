//! MM6 HUD layout and animation sequences resolved once from the installed tables.
use crate::{
    Assets,
    assets::{dift::IFT, doverlay::OverlayList, dsft::DSFT},
    save::buffs::PartyBuff,
};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Food,
    Gold,
    Panel(PartyBuff),
    World(PartyBuff),
}

pub enum Art {
    Icon(String),
    Sprite { name: String, palette: u16 },
}

pub struct Animation {
    pub source: Source,
    origin: (i32, i32),
    frames: Vec<(Art, u64)>,
    period: u64,
}

impl Animation {
    pub fn art(&self) -> impl Iterator<Item = &Art> {
        self.frames.iter().map(|(art, _)| art)
    }

    pub fn ticks(&self) -> u64 {
        self.period * 8
    }

    // 0x4895E0 and 0x444130 advance strictly after the boundary.
    pub fn frame(&self, ticks: u64) -> Option<usize> {
        let mut phase = (ticks / 8) % self.period;
        self.frames.iter().position(|(_, duration)| {
            if phase <= *duration {
                return true;
            }
            phase -= duration;
            false
        })
    }

    // 0x4918E0 anchors the last scanline at y. 0x43634C centers world overlays.
    pub fn top_left(&self, width: i32, height: i32) -> (i32, i32) {
        let (x, y) = self.origin;
        match self.source {
            Source::Food | Source::Gold => (x, y),
            Source::Panel(_) => (x + 1 - width / 2, y + 1 - height),
            Source::World(_) => (x + 1 - width / 2, y + 1 - height + height / 2),
        }
    }
}

pub(super) fn load(assets: &Assets, dsft: &DSFT) -> Vec<Arc<Animation>> {
    use PartyBuff::*;
    use Source::*;
    let mut animations = Vec::new();
    let mut add = |source, origin, total: i16, frames: Option<Vec<(Art, u64)>>| {
        let Some(frames) = frames.filter(|v| !v.is_empty() && total > 0) else {
            log::warn!("Invalid HUD animation for {source:?}");
            return;
        };
        animations.push(Arc::new(Animation {
            source,
            origin,
            period: total as u64,
            frames,
        }));
    };
    // 0x457C90
    match IFT::load(assets) {
        Ok(ift) => {
            for (source, name, origin) in [(Food, "glow03", (479, 329)), (Gold, "glow05", (585, 332))] {
                let Some(group) = ift.find_group(name) else {
                    log::warn!("Missing DIFT group {name}");
                    continue;
                };
                let frames = group
                    .iter()
                    .map(|f| Some((Art::Icon(f.icon_name.clone()), f.time.try_into().ok()?)))
                    .collect();
                add(source, origin, group[0].total_time, frames);
            }
        }
        Err(e) => log::warn!("dift.bin: {e}"),
    }
    let overlays = match OverlayList::load(assets) {
        Ok(table) => table,
        Err(e) => {
            log::warn!("doverlay.bin: {e}");
            return animations;
        }
    };
    for (source, id, origin) in [
        // 0x435500..0x4358E8
        (Panel(FeatherFall), 10013, (500, 254)),
        (Panel(Fire), 10009, (521, 254)),
        (Panel(Electricity), 10010, (543, 254)),
        (Panel(Cold), 10011, (567, 254)),
        (Panel(Poison), 10012, (588, 254)),
        (Panel(Magic), 10014, (610, 254)),
        (Panel(Eye), 10015, (556, 30)),
        // 0x435BD8..0x435C04, slots 201–203
        (World(WaterWalk), 10005, (40, 326)),
        (World(GuardianAngel), 10007, (23, 24)),
        (World(Fly), 10008, (447, 17)),
    ] {
        let Some(group) = overlays.frames(id, dsft) else {
            log::warn!("Missing DOverlay sequence {id}");
            continue;
        };
        let frames = group
            .iter()
            .map(|f| {
                Some((
                    Art::Sprite {
                        name: f.sprite_name()?,
                        palette: f.palette_id.try_into().ok()?,
                    },
                    f.time.try_into().ok()?,
                ))
            })
            .collect();
        add(source, origin, group[0].time_total, frames);
    }
    animations
}
