//! Keep every item in its original location until a legal drop commits.
use openmm_data::games::equipment::Slot;

pub(super) const WIDTH: u32 = 14;
pub(super) const HEIGHT: u32 = 9;
pub(super) const STEP: u32 = 32;
pub(super) type Cell = (u32, u32);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Location {
    Grid(Cell),
    Worn(Slot),
}

pub(super) struct Entry {
    pub id: u16,
    pub size: Cell,
    pub slot: Option<Slot>,
    pub location: Location,
}

#[derive(Default)]
pub(super) struct Pack(pub Vec<Entry>);

impl Pack {
    pub fn hit(&self, (x, y): Cell) -> Option<usize> {
        self.0
            .iter()
            .position(|e| matches!(e.location, Location::Grid((i, j)) if x >= i && y >= j && x - i < e.size.0 && y - j < e.size.1))
    }

    pub fn worn(&self, slot: Slot) -> Option<usize> {
        self.0.iter().position(|e| e.location == Location::Worn(slot))
    }

    pub(super) fn fits(&self, index: usize, (x, y): Cell) -> bool {
        let (w, h) = self.0[index].size;
        x <= WIDTH.saturating_sub(w)
            && y <= HEIGHT.saturating_sub(h)
            && w <= WIDTH
            && h <= HEIGHT
            && (x..x + w).all(|i| (y..y + h).all(|j| self.hit((i, j)).is_none_or(|other| other == index)))
    }

    pub fn place(&mut self, index: usize, cell: Cell) -> bool {
        if !self.fits(index, cell) {
            return false;
        }
        self.0[index].location = Location::Grid(cell);
        true
    }

    pub fn toggle(&mut self, index: usize) -> bool {
        match self.0[index].location {
            Location::Grid(_) => {
                let Some(slot) = self.0[index].slot else { return false };
                if self.worn(slot).is_some() {
                    return false;
                }
                self.0[index].location = Location::Worn(slot);
                true
            }
            Location::Worn(_) => {
                for x in 0..WIDTH {
                    for y in 0..HEIGHT {
                        if self.place(index, (x, y)) {
                            return true;
                        }
                    }
                }
                false
            }
        }
    }

    pub fn add(&mut self, id: u16, slot: Option<Slot>, pixels: Cell, cell: Cell) -> bool {
        // Native slots allow a small overhang (e.g. VII's 34px sword uses one column).
        let extent = |v: u32| ((v + 14) / STEP).max(1);
        let index = self.0.len();
        self.0.push(Entry {
            id,
            slot,
            size: (extent(pixels.0), extent(pixels.1)),
            location: Location::Grid(cell),
        });
        if !self.fits(index, cell) {
            self.0.pop();
            return false;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moves_are_atomic_even_with_a_full_pack() {
        let mut bag = Pack::default();
        assert!(bag.add(1, Some(Slot::Hand), (34, 156), (0, 0)));
        assert_eq!(bag.hit((0, 4)), Some(0));
        assert_eq!(bag.hit((1, 0)), None);
        assert!(bag.place(0, (0, 1)));
        assert!(!bag.place(0, (13, 5)));
        assert!(bag.toggle(0));
        assert!(bag.add(2, None, (WIDTH * STEP, HEIGHT * STEP), (0, 0)));
        assert!(!bag.toggle(0));
        assert!(!bag.place(0, (0, 1)));
        assert!(!bag.toggle(1));
        assert_eq!(bag.worn(Slot::Hand), Some(0));
        assert_eq!(bag.hit((0, 1)), Some(1));
    }
}
