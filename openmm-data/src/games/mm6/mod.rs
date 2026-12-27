use super::Edition;
pub(super) const EDITION: Edition = Edition {
    folder: "mm6",
    title: "The Mandate of Heaven",
    first_map: "oute3",
    tables: "icons",
    terrain_offset: 176,
    normals: false,
};
pub mod save;
pub mod tables;
