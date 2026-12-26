//! Runtime locations and quest choices from npcdata.bin. The name field is
//! a pointer in the old process. Display names still come from NPCdata.txt.
use super::file::SaveFile;

const RECORD_SIZE: usize = 0x3c;
const COUNT: usize = 400;
const PICTURE: usize = 0x04;
const FLAGS: usize = 0x08;
const HIRED: i32 = 0x80;
const HOUSE: usize = 0x14;
const EVENTS: usize = 0x24;

#[derive(Debug, Clone)]
pub struct SavedNpc {
    pub id: i32,
    pub location: i32,
    pub topics: [i32; 3],
    pub hired: bool,
}

#[test]
fn saved_topics_include_cleared_slots() {
    let save = SaveFile::open("../data/mm6/data/new.lod").unwrap();
    let rows = save.npcs().unwrap();
    let npc = rows.iter().find(|npc| npc.id == 1).unwrap();
    assert_eq!(npc.location, 92);
    if crate::save::is_newsorpi(&save) {
        assert_eq!(npc.topics, [2, 0, 0]);
    }
    assert!(parse(&[0; RECORD_SIZE]).is_none());
}

impl SaveFile {
    pub fn npcs(&self) -> Option<Vec<SavedNpc>> {
        parse(&self.get_file_ci("npcdata.bin")?)
    }
}

fn parse(data: &[u8]) -> Option<Vec<SavedNpc>> {
    if data.len() != RECORD_SIZE * COUNT {
        return None;
    }
    Some(
        data.chunks_exact(RECORD_SIZE)
            .enumerate()
            .skip(1)
            .filter_map(|(id, row)| {
                let field = |at: usize| i32::from_le_bytes(row[at..at + 4].try_into().unwrap());
                if field(PICTURE) == 0 && field(0) == 0 {
                    return None;
                }
                Some(SavedNpc {
                    id: id as i32,
                    location: field(HOUSE),
                    topics: std::array::from_fn(|i| field(EVENTS + 4 * i)),
                    hired: field(FLAGS) & HIRED != 0,
                })
            })
            .collect(),
    )
}
