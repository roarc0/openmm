use super::Edition;
pub(super) const EDITION: Edition = Edition {
    folder: "mm7",
    title: "For Blood and Honor",
    first_map: "out01",
    tables: "events",
    terrain_offset: 176,
    normals: true,
};

pub(super) const POPULATION: super::population::Layout = super::population::Layout {
    actor_size: 836,
    monster_id: 96,
    position: 142,
    monster_size: 152,
};
