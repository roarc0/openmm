pub mod roster;
use super::Edition;
pub(super) const EDITION: Edition = Edition {
    folder: "mm8",
    title: "Day of the Destroyer",
    first_map: "out01",
    tables: "englisht",
    terrain_offset: 180,
    normals: true,
};

pub(super) const POPULATION: super::population::Layout = super::population::Layout {
    actor_size: 972,
    monster_id: 106,
    position: 150,
    monster_size: 184,
};
