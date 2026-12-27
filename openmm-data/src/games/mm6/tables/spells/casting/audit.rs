//! Check the installed executable against the complete book-to-cast path.
use super::*;
use crate::{save::character::CHARACTER_SIZE, utils::find_path_case_insensitive};

#[test]
#[ignore = "requires installed MM6 spellbooks and executable"]
fn all_spellbooks_match_native_mastery_costs_recovery_and_sounds() {
    let assets = crate::assets::test_lod().expect("installed MM6 archives required for spell audit");
    let path = find_path_case_insensitive(assets.game_dir().parent().unwrap(), "MM6.exe")
        .expect("installed MM6.exe required for spell audit");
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
            // Moon Ray resolves damage in its own cast handler. The last two
            // damage entries also have dedicated delayed and control effects.
            let expected_attack = match damage_handler(&exe, id) {
                0x47f565 => id == 96,
                0x47f550 => {
                    assert!(matches!(cast.effect, Some(Effect::Armageddon { damage: 55, .. })));
                    false
                }
                0x47f55e => {
                    assert!(matches!(cast.effect, Some(Effect::Control { id: 99, .. })));
                    false
                }
                _ => true,
            };
            assert_eq!(
                matches!(cast.effect, Some(Effect::Attack(_))),
                expected_attack,
                "spell {id}"
            );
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

/// Follow the byte selector and jump table at MM6 0x47f0a0. IDs below
/// two bypass both tables and return zero through the default branch.
fn damage_handler(exe: &[u8], id: usize) -> u32 {
    if id < 2 {
        return 0x47f565;
    }
    let selector = exe[0x7f604 + id - 2];
    let offset = 0x7f56c + 4 * usize::from(selector);
    u32::from_le_bytes(exe[offset..offset + 4].try_into().unwrap())
}
