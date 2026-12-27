use std::error::Error;

use crate::Assets;
use crate::assets::{billboard::Billboard, blv::BlvDecoration};

/// A single resolved decoration (billboard/spawn point) from an outdoor map.
#[derive(Clone)]
pub struct DecorationEntry {
    pub hidden: bool,
    /// MM6 world coordinates [x, y, z].
    pub position: [i32; 3],
    /// Resolved sprite root name (e.g. "shp" for a directional tree, "fount1" for a fountain).
    pub sprite_name: String,
    /// True if the sprite has directional variants ({root}0..{root}4).
    pub is_directional: bool,
    /// World-space width (DSFT scale already applied; 0.0 for directional sprites).
    pub width: f32,
    /// World-space height (DSFT scale already applied; 0.0 for directional sprites).
    pub height: f32,
    /// Sound ID for ambient sound playback (0 = none).
    pub sound_id: u16,
    /// Event ID for interaction triggers.
    pub event_id: i16,
    /// Original index in the ODM billboard list (for event correlation during spawn).
    pub billboard_index: usize,
    /// Facing yaw in radians, converted from MM6 direction_degrees.
    pub facing_yaw: f32,
    /// Declist ID used to resolve sprite name, SFT frame, and scale via LodDecoder::billboard().
    pub declist_id: u16,
    /// Number of animation frames in the DSFT group (1 = static, >1 = animated loop).
    pub num_frames: usize,
    /// Seconds per animation frame (0.15 normal, 0.30 for is_slow_loop decorations).
    pub frame_duration: f32,
    /// Flicker rate in Hz (0.0 = no flicker). Driven by is_flicker_{slow,medium,fast} flags.
    pub flicker_rate: f32,
    /// Point-light emission radius in MM6 world units (0 = no light).
    pub light_radius: u16,
    /// Decoration type from ddeclist.bin.
    pub dec_type: u16,
    /// Human-readable name from ddeclist.bin (e.g. "fountain", "tree").
    pub display_name: Option<String>,
    /// Event variable / parameter passed to the event script on activation.
    pub event_variable: i16,
    /// Proximity radius in MM6 units for trigger activations (0 = no trigger).
    pub trigger_radius: i16,
    /// If true, this decoration does not block player movement.
    pub no_block_movement: bool,
    /// If true, decoration emits fire particles.
    pub emit_fire: bool,
    /// If true, decoration plays its sound at dawn.
    pub sound_on_dawn: bool,
    /// If true, decoration plays its sound at dusk.
    pub sound_on_dusk: bool,
    /// If true, decoration emits smoke particles.
    pub emit_smoke: bool,
}

/// Per-map decoration roster built from ODM billboard data.
#[derive(Clone)]
pub struct Decorations {
    entries: Vec<DecorationEntry>,
}

impl Decorations {
    /// Return an empty decoration roster (e.g. for maps with no billboards).
    pub fn empty() -> Self {
        Decorations { entries: Vec::new() }
    }

    /// Build a decoration roster from the ODM billboard list.
    ///
    /// Filters out marker, and no-draw decorations.
    /// Resolves sprite names, detects directional sprites, pre-extracts DSFT scale,
    /// and pre-computes world dimensions for non-directional sprites.
    pub fn load(assets: &Assets, odm_billboards: &[Billboard]) -> Result<Self, Box<dyn Error>> {
        let lod = assets.lod();
        let mut entries = Vec::new();

        for (billboard_index, bb) in odm_billboards.iter().enumerate() {
            // Resolve declist item; skip if not found
            let Some(declist_item) = lod.billboard_item(bb.data.declist_id) else {
                log::warn!(
                    "decorations: declist_id {} not found for billboard {}",
                    bb.data.declist_id,
                    billboard_index
                );
                continue;
            };

            // MM6 outdoor maps include inert placements of descriptor zero (the null frame).
            // Keep the original billboard indices for scripts that target later placements.
            if bb.data.declist_id == 0
                && declist_item.sft_index() == 0
                && bb.data.event == 0
                && bb.data.trigger_radius == 0
                && declist_item
                    .name()
                    .is_some_and(|name| name.eq_ignore_ascii_case(&bb.declist_name))
            {
                continue;
            }

            // Skip markers and no-draw decorations
            if declist_item.is_marker() || declist_item.is_no_draw() {
                continue;
            }

            let sound_id = declist_item.sound_id;
            let event_id = bb.data.event;
            let position = bb.data.position;
            // direction_degrees is in a 2048-unit full-circle (1 unit = PI/1024 radians)
            let facing_yaw = bb.data.direction_degrees as f32 * std::f32::consts::PI / 1024.0;

            // Animation and flicker attributes from the declist item
            let flicker_rate = if declist_item.is_flicker_fast() {
                4.0_f32
            } else if declist_item.is_flicker_medium() {
                2.0_f32
            } else if declist_item.is_flicker_slow() {
                1.0_f32
            } else {
                0.0_f32
            };
            let frame_duration = if declist_item.is_slow_loop() {
                0.30_f32
            } else {
                0.15_f32
            };

            // Check for directional sprites
            let name = &bb.declist_name;
            let (sprite_name, is_directional, width, height) = if let Some(root) = find_directional_root(name, assets) {
                (root, true, 0.0_f32, 0.0_f32)
            } else {
                // Non-directional: pre-compute world dimensions
                let (w, h) = lod
                    .billboard(name, bb.data.declist_id)
                    .map(|sprite| sprite.dimensions())
                    .unwrap_or((1.0, 1.0));
                (name.clone(), false, w, h)
            };

            let num_frames = if is_directional {
                1 // Directional animation handled separately
            } else {
                lod.billboard_animation_frame_count(bb.data.declist_id)
            };

            entries.push(DecorationEntry {
                hidden: bb.data.is_original_invisible(),
                position,
                sprite_name,
                is_directional,
                width,
                height,
                sound_id,
                event_id,
                billboard_index,
                facing_yaw,
                declist_id: bb.data.declist_id,
                num_frames,
                frame_duration,
                flicker_rate,
                light_radius: declist_item.light_radius,
                dec_type: declist_item.dec_type,
                display_name: declist_item.display_name(),
                event_variable: bb.data.event_variable,
                trigger_radius: bb.data.trigger_radius,
                no_block_movement: declist_item.is_no_block_movement(),
                emit_fire: declist_item.is_emit_fire(),
                sound_on_dawn: declist_item.is_sound_on_dawn(),
                sound_on_dusk: declist_item.is_sound_on_dusk(),
                emit_smoke: declist_item.is_emit_smoke(),
            });
        }

        Ok(Decorations { entries })
    }

    /// Build a decoration roster from a BLV indoor map's decoration list.
    ///
    /// BLV decorations use a string name (e.g. "Torch01") rather than a reliable
    /// declist_id (pristine files always store 0). We resolve via name-based lookup.
    /// Markers ("Party Start") and no-draw entries are filtered out.
    pub fn from_blv(assets: &Assets, blv_decorations: &[BlvDecoration]) -> Result<Self, Box<dyn Error>> {
        let mut entries = Vec::new();

        for (billboard_index, dec) in blv_decorations.iter().enumerate() {
            let name_lower = dec.name.to_lowercase();
            // Skip spawn markers and empty names
            if name_lower.is_empty() || name_lower.contains("party start") || name_lower.contains("partystart") {
                continue;
            }

            let source = DecorationSource {
                position: dec.position,
                billboard_index,
                event_id: dec.event,
                event_variable: dec.event_variable,
                trigger_radius: dec.trigger_radius,
                facing_yaw: dec.direction_degrees as f32 * std::f32::consts::PI / 1024.0,
                hidden: dec.flags & 0x20 != 0,
            };
            if let Some(entry) = source.resolve(assets, &dec.name) {
                entries.push(entry);
            }
        }

        Ok(Decorations { entries })
    }

    pub fn entries(&self) -> &[DecorationEntry] {
        &self.entries
    }

    pub fn iter(&self) -> impl Iterator<Item = &DecorationEntry> {
        self.entries.iter()
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Detect whether a sprite name has directional variants by probing the LOD.
///
/// Strips trailing digits from `name` and progressively shortens the root,
/// testing whether `{root}0` and `{root}1` both exist in the sprites archive.
/// Returns the matching root if found, otherwise `None`.
fn find_directional_root(name: &str, assets: &Assets) -> Option<String> {
    let root = name.trim_end_matches(|c: char| c.is_ascii_digit());
    let mut try_root = root;
    while try_root.len() >= 3 {
        let lower = try_root.to_lowercase();
        let test0 = format!("sprites/{}0", lower);
        let test1 = format!("sprites/{}1", lower);
        if assets.get_bytes(&test0).is_ok() && assets.get_bytes(&test1).is_ok() {
            return Some(lower);
        }
        try_root = &try_root[..try_root.len() - 1];
    }
    None
}

#[cfg(test)]
#[path = "decorations_tests.rs"]
mod tests;

/// Dispatch tables 0x455298 (eligible IDs) and 0x4551D0 (roll handlers).
/// Keep the installation's data-driven selection separate from local EVT ids.
#[derive(Default)]
pub struct GlobalDecorations(Vec<u8>);
impl GlobalDecorations {
    pub(crate) fn read(exe: &[u8]) -> Self {
        let Some(table) = exe.get(0x551d0..0x55211) else {
            return Self::default();
        };
        let Some(eligible) = exe.get(0x55298..0x552d9) else {
            return Self::default();
        };
        if !exe
            .get(0x551a4..0x551a8)
            .is_some_and(|p| p == 0x45507fu32.to_le_bytes())
        {
            return Self::default();
        }
        Self(
            table
                .iter()
                .zip(eligible)
                .map(|(&branch, &skip)| if skip == 0 { branch } else { u8::MAX })
                .collect(),
        )
    }

    pub fn roll(&self, id: u16, mut random: impl FnMut(usize) -> usize) -> Option<u16> {
        let kind = *self.0.get(usize::from(id.checked_sub(118)?))?;
        if kind >= 10 {
            return None;
        }
        let r = random(100);
        // MM6.exe 0x455050. The selector byte indexes GLOBAL.EVT from 400.
        let selector = match kind {
            0 => {
                if r < 50 {
                    47
                } else {
                    48 + random(10)
                }
            }
            1 => {
                if r < 20 {
                    37
                } else {
                    36
                }
            }
            2 => 31 + [40, 70, 90].partition_point(|&v| v <= r),
            3 => 43 + r / 25,
            4 => 29 + r / 50,
            5 => 35,
            6 => 10 + (r / 10).saturating_sub(2),
            7 => 39 + [40, 70, 90].partition_point(|&v| v <= r),
            8 => 25 + [80, 90, 97].partition_point(|&v| v <= r),
            9 => {
                if r < 20 {
                    19
                } else {
                    23
                }
            }
            _ => return None,
        };
        Some(400 + selector as u16)
    }
}

#[test]
#[ignore = "requires installed MM6 outdoor maps"]
fn outdoor_null_billboards_are_skipped_without_renumbering() {
    let assets = Assets::new(crate::get_data_path()).unwrap();
    for file in ["outa1.odm", "outa3.odm", "outd3.odm", "oute2.odm"] {
        let map = crate::odm::Odm::load(&assets, file).unwrap();
        assert!(map.billboards.iter().any(|bb| bb.data.declist_id == 0), "{file}");
        let decorations = Decorations::load(&assets, &map.billboards).unwrap();
        assert!(decorations.iter().all(|d| d.declist_id != 0), "{file}");
        if file == "outa3.odm" {
            assert_eq!(decorations.entries()[0].billboard_index, 2);
        }
    }
}

#[test]
#[ignore = "requires installed MM6 archives and executable"]
fn original_decoration_rolls_select_global_scripts() {
    let Some(assets) = crate::test_lod() else { return };
    let table = &assets.data().decoration_events;
    let global = crate::EvtFile::parse(&assets, "global").unwrap();
    let mut ids = Vec::new();
    for id in 0..=200 {
        if table.roll(id, |_| 0).is_none() {
            continue;
        }
        ids.push(id);
        for r in 0..100 {
            let event = table.roll(id, |n| r % n).unwrap();
            assert!(global.events.contains_key(&event), "{id} {r} {event}");
        }
    }
    assert_eq!(
        ids,
        [118, 119, 120, 121, 146, 154, 155, 158, 162, 163, 164, 166, 167, 182]
    );
    assert_eq!(table.roll(163, |_| 29), Some(410));
    assert_eq!(table.roll(163, |_| 30), Some(411));
    assert_eq!(table.roll(182, |_| 20), Some(423));
}

#[test]
#[ignore = "requires installed MM6 archives"]
fn original_sprite_replacements_resolve() {
    let Some(assets) = crate::test_lod() else { return };
    let lod = assets.lod();
    let mut total = 0;
    for file in assets.files_in("games").unwrap() {
        let name = file.to_lowercase();
        let Some((stem, "odm" | "blv")) = name.rsplit_once('.') else {
            continue;
        };
        let evt = crate::EvtFile::parse(&assets, stem).unwrap();
        for step in evt.events.values().flatten() {
            if let crate::evt::GameEvent::SetSprite { sprite_name, .. } = &step.event {
                total += 1;
                if sprite_name == "0" {
                    continue;
                }
                let (id, _) = lod
                    .billboard_item_by_name(sprite_name)
                    .unwrap_or_else(|| panic!("{stem} {sprite_name}"));
                assert!(lod.billboard(sprite_name, id).is_some(), "{stem} {sprite_name}");
            }
        }
    }
    assert_eq!(total, 97);
}

/// Properties of a map placement that survive a SetSprite replacement.
struct DecorationSource {
    position: [i32; 3],
    billboard_index: usize,
    event_id: i16,
    event_variable: i16,
    trigger_radius: i16,
    facing_yaw: f32,
    hidden: bool,
}

impl DecorationEntry {
    pub fn replacement(&self, assets: &Assets, name: &str) -> Option<Self> {
        DecorationSource {
            position: self.position,
            billboard_index: self.billboard_index,
            event_id: self.event_id,
            event_variable: self.event_variable,
            trigger_radius: self.trigger_radius,
            facing_yaw: self.facing_yaw,
            hidden: false,
        }
        .resolve(assets, name)
    }
}

impl DecorationSource {
    fn resolve(self, assets: &Assets, name: &str) -> Option<DecorationEntry> {
        let Self {
            position,
            billboard_index,
            event_id,
            event_variable,
            trigger_radius,
            facing_yaw,
            hidden,
        } = self;
        let lod = assets.lod();
        let (declist_id, declist_item) = lod.billboard_item_by_name(name)?;
        if declist_item.is_marker() || declist_item.is_no_draw() {
            return None;
        }

        let sound_id = declist_item.sound_id;

        let flicker_rate = if declist_item.is_flicker_fast() {
            4.0_f32
        } else if declist_item.is_flicker_medium() {
            2.0_f32
        } else if declist_item.is_flicker_slow() {
            1.0_f32
        } else {
            0.0_f32
        };
        let frame_duration = if declist_item.is_slow_loop() {
            0.30_f32
        } else {
            0.15_f32
        };

        let (sprite_name, is_directional, width, height) = if let Some(root) = find_directional_root(name, assets) {
            (root, true, 0.0_f32, 0.0_f32)
        } else {
            let (w, h) = lod
                .billboard(name, declist_id)
                .map(|sprite| sprite.dimensions())
                .unwrap_or((1.0, 1.0));
            (name.to_lowercase(), false, w, h)
        };

        let num_frames = if is_directional {
            1
        } else {
            lod.billboard_animation_frame_count(declist_id)
        };

        Some(DecorationEntry {
            position,
            hidden,
            sprite_name,
            is_directional,
            width,
            height,
            sound_id,
            event_id,
            billboard_index,
            facing_yaw,
            declist_id,
            num_frames,
            frame_duration,
            flicker_rate,
            light_radius: declist_item.light_radius,
            dec_type: declist_item.dec_type,
            display_name: declist_item.display_name(),
            event_variable,
            trigger_radius,
            no_block_movement: declist_item.is_no_block_movement(),
            emit_fire: declist_item.is_emit_fire(),
            sound_on_dawn: declist_item.is_sound_on_dawn(),
            sound_on_dusk: declist_item.is_sound_on_dusk(),
            emit_smoke: declist_item.is_emit_smoke(),
        })
    }
}

#[test]
#[ignore = "uses the installed MM6 decoration tables"]
fn campaign_set_sprite_targets() {
    use crate::{
        blv::Blv,
        evt::{EvtFile, GameEvent},
        odm::Odm,
    };
    let Some(assets) = crate::test_lod() else { return };
    let mut count = 0;
    let mut missing = Vec::new();
    for file in assets.files_in("games").unwrap() {
        let file = file.to_ascii_lowercase();
        let Some((map, ext @ ("odm" | "blv"))) = file.rsplit_once('.') else {
            continue;
        };
        let evt = EvtFile::parse(&assets, map).unwrap();
        let mut roster = None;
        for s in evt.events.values().flatten() {
            let GameEvent::SetSprite {
                decoration_id,
                ref sprite_name,
                ..
            } = s.event
            else {
                continue;
            };
            count += 1;
            let decs = roster.get_or_insert_with(|| {
                if ext == "odm" {
                    Decorations::load(&assets, &Odm::load(&assets, &file).unwrap().billboards).unwrap()
                } else {
                    Decorations::from_blv(&assets, &Blv::load(&assets, &file).unwrap().decorations).unwrap()
                }
            });
            let Some(src) = decs.iter().find(|d| d.billboard_index == decoration_id as usize) else {
                missing.push(format!("{map}/{decoration_id}"));
                continue;
            };
            if sprite_name != "0" && !sprite_name.is_empty() {
                let Some(dest) = src.replacement(&assets, sprite_name) else {
                    missing.push(format!("{map}/{sprite_name}"));
                    continue;
                };
                assert_eq!(
                    (src.billboard_index, src.position, src.event_id),
                    (dest.billboard_index, dest.position, dest.event_id)
                );
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
    assert_eq!(count, 97);
}
