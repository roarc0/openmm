//! Native archive containers. Game-specific interpretation belongs to the caller.
pub use lod::{LodArchive, LodWriter, Version};
pub use smk::SmkArchive;
pub use snd::{SndArchive, SndWriter};

/// Metadata for a single file contained within an archive.
#[derive(Debug, Clone)]
pub struct ArchiveEntry {
    /// Original case-preserved filename from the archive.
    pub name: String,
    /// Size in bytes of the file content in the archive (potentially compressed).
    pub size: usize,
    /// Uncompressed size, if known/stored (0 if unknown or uncompressed).
    pub decompressed_size: usize,
    /// Bytes 12-15 of the LOD directory name field (after the null terminator).
    /// MM6 save LODs use this to tag entries written in the same save cycle —
    /// the current map's DDM/DLV shares its name_tail with party.bin.
    pub name_tail: [u8; 4],
}

impl ArchiveEntry {
    pub fn new(name: String, size: usize, decompressed_size: usize) -> Self {
        Self {
            name,
            size,
            decompressed_size,
            name_tail: [0; 4],
        }
    }

    pub fn with_name_tail(name: String, size: usize, decompressed_size: usize, name_tail: [u8; 4]) -> Self {
        Self {
            name,
            size,
            decompressed_size,
            name_tail,
        }
    }
}

/// A common interface for read-only access to an archive.
pub trait Archive {
    /// Return the list of files in their original stored order.
    fn list_files(&self) -> &[ArchiveEntry];

    /// Retrieve decompressed file bytes if supported, or raw bytes otherwise.
    fn get_file(&self, name: &str) -> Option<Vec<u8>>;

    /// Retrieve raw, unaltered bytes exactly as stored in the archive.
    fn get_file_raw(&self, name: &str) -> Option<Vec<u8>>;

    /// Fast check if a file exists (should be exact match / case-sensitive optionally as defined by implementation).
    fn contains(&self, name: &str) -> bool;
}

pub mod lod;
pub mod smk;
pub mod snd;
pub mod usage;
pub mod zlib;
