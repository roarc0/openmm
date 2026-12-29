//! VI table schemas and rules. Shared binary formats stay in assets.
pub mod autonotes;
pub mod awards;
pub mod class;
pub mod dchest;
pub mod ddeclist;
pub mod dift;
pub mod dmonlist;
pub mod dobjlist;
pub mod doll;
pub mod doverlay;
pub mod dpft;
pub mod dsft;
pub mod dsounds;
pub mod global_text;
pub mod house_services;
pub mod interface;
pub mod items;
pub mod mapstats;
pub mod merchant;
pub mod monsters;
pub mod npcbtb;
pub mod npcnames;
pub mod npcnews;
pub mod npcprof;
pub mod npctext;
pub mod npctopic;
pub mod passwords;
pub mod portraits;
pub mod proftext;
pub mod progression;
pub mod quests;
pub mod scroll;
pub mod skills;
pub mod spells;
pub mod stats;
pub mod tft;
pub mod trans;
pub mod twodevents;
pub mod weather;
use crate::{
    Assets,
    assets::provider::{decorations, npc},
};
use std::collections::HashMap;
use std::error::Error;
/// Global game data loaded once at startup — map-independent, shared across all maps.
pub struct StaticGameData {
    pub sky_colors: crate::utils::time::SkyColors,
    pub fog_chances: weather::FogChances,
    pub projectiles: dobjlist::projectile::Projectiles,
    pub interface: interface::Interface,
    pub decoration_events: decorations::GlobalDecorations,
    pub text: global_text::GlobalText,
    pub growth: Option<progression::Growth>,
    pub houses: Option<std::sync::Arc<crate::TwoDEvents>>,
    /// Sprite-frame table (icons/dsft.bin)
    pub dsft: dsft::DSFT,
    /// Monster species list (icons/dmonlist.bin)
    pub monlist: dmonlist::MonsterList,
    /// Per-variant monster display names and stats (icons/monsters.txt).
    pub monsters: monsters::MonsterStatsTable,
    /// Per-map monster configuration (icons/mapstats.txt).
    pub mapstats: mapstats::MapStats,
    door_sounds: Vec<u16>,
    /// Global NPC metadata table (icons/npcdata.txt).
    pub street_npcs: Option<npc::StreetNpcs>,
    pub street_portraits: npc::StreetPortraits,
    /// Name pool (icons/npcnames.txt) for fallback peasant name generation.
    pub name_pool: Option<npcnames::NpcNamePools>,
    /// NPC profession definitions (icons/npcprof.txt).
    pub prof_table: Option<npcprof::NpcProfTable>,
    /// Regional NPC news lines (icons/npcnews.txt).
    pub news_table: Option<npcnews::NpcNewsTable>,
    /// Award/achievement definitions (icons/awards.txt).
    pub awards_table: Option<awards::AwardsTable>,
    /// Auto-journal entry definitions (icons/autonote.txt).
    pub note_tabs: autonotes::NoteTabs,
    pub autonotes_table: Option<autonotes::AutonotesTable>,
    /// Item definitions (icons/items.txt).
    pub items_table: Option<items::ItemsTable>,
    /// Native per-mastery costs, delays and spell sounds.
    pub portals: crate::save::travel::Portals,
    pub casting: spells::casting::CastingTable,
    /// Spell definitions (icons/spells.txt).
    pub spells_table: Option<spells::SpellsTable>,
    /// Player class descriptions (icons/class.txt).
    pub class_table: Option<class::ClassTable>,
    /// NPC beg/bribe/threat flags and greeting messages (icons/npcbtb.txt).
    pub npcbtb_table: Option<npcbtb::NpcBtbTable>,
    /// NPC dialogue text strings (icons/npctext.txt).
    pub npctext_table: Option<npctext::NpcTextTable>,
    /// NPC dialogue topic labels (icons/npctopic.txt).
    pub npctopic_table: Option<npctopic::NpcTopicTable>,
    /// NPC profession day-of-week dialogue (icons/PROFTEXT.txt).
    pub proftext_table: Option<proftext::ProfTextTable>,
    /// Scroll item text strings (icons/scroll.txt).
    pub scroll_table: Option<scroll::ScrollTable>,
    /// Area transition descriptions (icons/trans.txt).
    pub trans_table: Option<trans::TransTable>,
    /// Dungeon password questions and answers (icons/passwords.txt).
    pub passwords_table: Option<passwords::PasswordsTable>,
    /// Merchant dialogue strings (icons/merchant.txt).
    pub merchant_table: Option<merchant::MerchantTable>,
    /// Decoration descriptors (icons/ddeclist.bin).
    pub ddeclist: ddeclist::DDecList,
    /// QBit ID → human-readable label (icons/quests.txt).
    pub quests: quests::QuestNames,
}

impl StaticGameData {
    /// VI 0x4603ec uses the one-based MapStats index. Slot zero is reserved.
    pub fn door_sound(&self, filename: &str) -> Option<u32> {
        let index = self
            .mapstats
            .maps
            .iter()
            .position(|m| m.filename.eq_ignore_ascii_case(filename))?;
        let id = *self.door_sounds.get(index + 1)?;
        (id > 0 && id < u16::MAX).then_some(u32::from(id))
    }

    pub fn load(assets: &Assets) -> Result<Self, Box<dyn Error>> {
        let dsft = dsft::DSFT::load(assets)?;
        let monlist = dmonlist::MonsterList::load(assets)?;
        let mut monsters_txt = monsters::MonsterStatsTable::load(assets)?;
        // 0x404468, 0x403E5F and 0x4030BF read the first frame's group time.
        let lengths: HashMap<_, _> = dsft
            .frames
            .iter()
            .filter(|f| f.time_total > 0)
            .filter_map(|f| {
                Some((
                    f.group_name()?.to_ascii_lowercase(),
                    (f.time_total as u16).saturating_mul(8),
                ))
            })
            .collect();
        for stats in monsters_txt.entries.values_mut() {
            if let Some(desc) = stats.id.checked_sub(1).and_then(|id| monlist.get(usize::from(id))) {
                stats.animation_ticks = [2, 3, 5, 4].map(|index| {
                    lengths
                        .get(&desc.sprite_names[index].to_ascii_lowercase())
                        .copied()
                        .unwrap_or(0)
                });
            }
        }
        let mapstats = mapstats::MapStats::load(assets)?;
        let ddeclist = ddeclist::DDecList::load(assets)?;

        let name_pool = npcnames::NpcNamePools::load(assets).ok();
        let street_npcs = npc::StreetNpcs::load(assets).ok();

        let prof_table = npcprof::NpcProfTable::load(assets).ok();
        let news_table = npcnews::NpcNewsTable::load(assets).ok();
        let awards_table = awards::AwardsTable::load(assets).ok();
        let autonotes_table = autonotes::AutonotesTable::load(assets).ok();
        let items_table = items::ItemsTable::load(assets).ok();
        let spells_table = spells::SpellsTable::load(assets).ok();
        let class_table = class::ClassTable::load(assets).ok();
        let npcbtb_table = npcbtb::NpcBtbTable::load(assets).ok();
        let npctext_table = npctext::NpcTextTable::load(assets).ok();
        let npctopic_table = npctopic::NpcTopicTable::load(assets).ok();
        let proftext_table = proftext::ProfTextTable::load(assets).ok();
        let scroll_table = scroll::ScrollTable::load(assets).ok();
        let trans_table = trans::TransTable::load(assets).ok();
        let passwords_table = passwords::PasswordsTable::load(assets).ok();
        let merchant_table = merchant::MerchantTable::load(assets).ok();

        let exe = assets
            .game_dir()
            .parent()
            .and_then(|p| crate::utils::find_path_case_insensitive(p, "MM6.exe"))
            .and_then(|path| std::fs::read(path).ok())
            .filter(|data| data.starts_with(b"MZ"))
            .unwrap_or_default();
        let quests = quests::QuestNames::load(assets).unwrap_or_default();

        Ok(Self {
            text: global_text::GlobalText::load(assets).unwrap_or_default(),
            sky_colors: crate::utils::time::SkyColors::read(&exe).unwrap_or_default(),
            door_sounds: read_door_sounds(&exe),
            fog_chances: weather::FogChances::read(&exe).unwrap_or_default(),
            projectiles: dobjlist::projectile::Projectiles::load(assets, &exe),
            decoration_events: decorations::GlobalDecorations::read(&exe),
            portals: crate::save::travel::Portals::read(&exe, assets),
            casting: spells::casting::CastingTable::read(&exe),
            interface: interface::Interface::load(assets, &exe, &dsft),
            growth: progression::Growth::read(&exe),
            houses: crate::TwoDEvents::parse(assets)
                .map(std::sync::Arc::new)
                .map_err(|e| log::warn!("2devents: {e}"))
                .ok(),
            dsft,
            monlist,
            monsters: monsters_txt,
            mapstats,
            street_npcs,
            street_portraits: npc::StreetPortraits::load(assets).unwrap_or_else(|| {
                log::warn!("No compatible MM6.exe street portrait tables found. Generated NPCs will have no portrait.");
                Default::default()
            }),
            name_pool,
            prof_table,
            news_table,
            awards_table,
            note_tabs: autonotes::NoteTabs::load(&exe, autonotes_table.as_ref()),
            autonotes_table,
            items_table,
            spells_table,
            class_table,
            npcbtb_table,
            npctext_table,
            npctopic_table,
            proftext_table,
            scroll_table,
            trans_table,
            passwords_table,
            merchant_table,
            ddeclist,
            quests,
        })
    }
}

// Windows VI b804fda03f56. Check the indexed load before trusting its
// address. Unknown executable layouts leave door playback unavailable.
fn read_door_sounds(exe: &[u8]) -> Vec<u16> {
    if exe.get(0x603ec..0x603f4) != Some(&[0x66, 0x8b, 0x3c, 0x45, 0x74, 0x3b, 0x4c, 0]) {
        return Vec::new();
    }
    exe.get(0xc3b74..0xc3b74 + 68 * 2)
        .unwrap_or_default()
        .as_chunks::<2>()
        .0
        .iter()
        .copied()
        .map(u16::from_le_bytes)
        .collect()
}
