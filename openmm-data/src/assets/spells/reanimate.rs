//! MM6 spell 89. The description suggests a partial heal, but 0x429249
//! rejects targets above the threshold and 0x40353d gives full HP.

#[test]
fn cap_is_inclusive_and_rank_dependent() {
    for (rank, max) in [30, 60, 90].into_iter().enumerate() {
        assert!(eligible(3, rank, max));
        assert!(!eligible(3, rank, max + 1));
    }
    assert!(!eligible(3, 3, 1));
    assert!(!eligible(3, 0, 0));
}

/// 0x429148 asks the corpse picker for a target within this radius.
pub const RANGE: u16 = 4096;

/// 0x429104 uses 10, 20 and 30 points per Dark Magic skill level.
pub fn eligible(level: i16, rank: usize, max_hp: i16) -> bool {
    max_hp > 0
        && [10, 20, 30]
            .get(rank)
            .is_some_and(|&factor| max_hp <= level.saturating_mul(factor))
}
