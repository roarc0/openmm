//! Check the installed executable against the complete book-to-cast path.
use super::*;
use crate::{save::character::CHARACTER_SIZE, utils::find_path_case_insensitive};

#[test]
#[ignore = "requires installed MM6 spellbooks and executable"]
fn all_spellbooks_match_native_mastery_costs_recovery_and_sounds() {
    let assets = crate::assets::test_lod().unwrap();
    let path = find_path_case_insensitive(assets.game_dir().parent().unwrap(), "MM6.exe").unwrap();
    let exe = std::fs::read(path).unwrap();
    let word = |i| i16::from_le_bytes([exe[i], exe[i + 1]]);
    let data = assets.data();
    let spells = data.spells_table.as_ref().unwrap();
    let items = data.items_table.as_ref().unwrap();
    let table = &data.casting;
    assert_eq!(spells.spells.len(), SCHOOLS * PER_SCHOOL);
    assert!(table.prepare_scroll(0).is_none());
    assert!(table.prepare_scroll(100).is_none());
    for id in 1..=SCHOOLS * PER_SCHOOL {
        let spell = spells.get(id as u16).unwrap();
        assert_eq!(usize::from(spell.index), id);
        let mut caster = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
        let skill = 12 + (id - 1) / PER_SCHOOL;
        caster.skills[skill] = 5;
        assert!(table.prepare(&caster, id).is_none());
        assert!(caster.receive_item(&assets, 299 + id as u16));
        assert_eq!(caster.read_book(caster.pack_item(0).unwrap(), items), Ok(id));
        let mut caster = SaveCharacter::parse(&caster.to_bytes());
        let base = 0xbdd70 + id * 14;
        for (rank, flags) in [0, 64, 128].into_iter().enumerate() {
            caster.skills[skill] = 5 | flags;
            let cast = table.prepare(&caster, id).unwrap();
            let adjustment = match id {
                47 | 78 | 80 => 5,
                88 => 25,
                _ => 0,
            };
            assert_eq!(cast.cost, word(base + 2 * rank), "spell {id} rank {rank}");
            assert_eq!(
                cast.recovery,
                word(base + 6 + 2 * rank) - adjustment,
                "spell {id} rank {rank}"
            );
            assert_eq!(cast.sound, word(0xc28e0 + 2 * id) as u32, "spell {id}");
            assert!(cast.effect.is_some(), "spell {id} rank {rank}");
            if rank == 2 {
                let scroll = table.prepare_scroll(id).unwrap();
                assert_eq!(scroll.cost, 0);
                assert_eq!(scroll.recovery, cast.recovery);
                assert_eq!(scroll.effect, cast.effect);
            }
        }
        caster.skills[skill] = 0;
        assert!(table.prepare(&caster, id).is_none());
    }
}
