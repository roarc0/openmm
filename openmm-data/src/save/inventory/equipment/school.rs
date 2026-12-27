//! Effective school skill used by player casts. Mastery remains on the original skill byte.
use super::{Location, SaveCharacter, Slot};

// 0x4227e1–0x422adb passes these special enchantments to the intact gear scan at 0x47d5a0.
const ENCHANTMENTS: [u32; 9] = [30, 26, 34, 29, 33, 32, 27, 31, 28];

impl SaveCharacter {
    pub(crate) fn school_power(&self, page: usize) -> i16 {
        let mut power = i16::from(self.school_skill(page) & 63);
        if power == 0 {
            return 0;
        }
        let equipped = |slot| self.inspect_item(Location::Worn(slot)).filter(|item| !item.broken());
        if Slot::ALL
            .into_iter()
            .filter_map(equipped)
            .any(|item| u32::from_le_bytes(item.bytes[12..16].try_into().unwrap()) == ENCHANTMENTS[page])
        {
            power += power / 2;
        }
        // 0x42280f tests Morgan in the amulet slot. 0x422911 and 0x422a79 scan the
        // six rings for Igraine and Guinevere. Each applies after the enchantment.
        let artifact = match page {
            0..=3 => equipped(Slot::Amulet).is_some_and(|item| item.id == 414),
            4..=6 => Slot::RINGS.into_iter().filter_map(equipped).any(|item| item.id == 413),
            _ => Slot::RINGS.into_iter().filter_map(equipped).any(|item| item.id == 412),
        };
        if artifact {
            power += power / 2;
        }
        power
    }
}

#[test]
fn school_items_stack_in_order_once_and_ignore_broken_links() {
    use super::{FLAGS, ITEM_SIZE, ITEMS};
    for (page, enchantment) in ENCHANTMENTS.into_iter().enumerate() {
        let mut c = SaveCharacter::parse(&[0; crate::save::character::CHARACTER_SIZE]);
        let (slot, id) = match page {
            0..=3 => (Slot::Amulet, 414_u16),
            4..=6 => (Slot::Ring6, 413),
            _ => (Slot::Ring6, 412),
        };
        for (i, link) in [Slot::Ring1, Slot::Ring2, slot].into_iter().enumerate() {
            c.raw[link.offset()] = (i + 1) as u8;
            let at = ITEMS + i * ITEM_SIZE;
            if i == 2 {
                c.raw[at..at + 2].copy_from_slice(&id.to_le_bytes());
            } else {
                c.raw[at] = 1;
                c.raw[at + 12..at + 16].copy_from_slice(&enchantment.to_le_bytes());
            }
        }
        assert_eq!(c.school_power(page), 0);
        c.skills[12 + page] = 0x85;
        assert_eq!(c.school_power(page), 10);
        c.raw[ITEMS + 2 * ITEM_SIZE + FLAGS] = 2;
        assert_eq!(c.school_power(page), 7);
        c.raw[ITEMS + FLAGS] = 2;
        c.raw[ITEMS + ITEM_SIZE + FLAGS] = 2;
        assert_eq!(c.school_power(page), 5);
    }
}
