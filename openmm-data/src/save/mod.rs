//! MM6 native save-file parsers (header, party, character, clock).
//!
//! Each sub-module owns one binary chunk from a `.mm6` LOD save archive
//! and provides parse + round-trip serialization.

pub mod buffs;
pub mod character;
pub mod clock;
pub mod file;
pub mod header;
pub mod inventory;
pub mod npc;
pub mod party;
pub mod rest;
pub mod travel;

// Convenience re-exports for common types.
pub use file::{SaveFile, list_saves};
pub use header::SaveHeader;
pub use party::SaveParty;

/// Two known new.lod templates ship with different parties. Identify the
/// template using raw header bytes, independently of the parser under test.
#[cfg(test)]
fn is_newsorpi(save: &SaveFile) -> bool {
    save.get_file("header.bin").unwrap().starts_with(b"NEWSORPI\0")
}
