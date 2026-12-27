//! Keep every item in its original location until a legal drop commits.
use openmm_data::games::equipment::Slot;

pub(super) const RINGS: usize = 6;
pub(super) const WIDTH: u32 = 14;
pub(super) const HEIGHT: u32 = 9;
pub(super) const STEP: u32 = 32;
pub(super) type Cell = (u32, u32);

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Location {
    Grid(Cell),
    Worn(Slot, usize),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Deserialize)]
pub(in super::super) enum Bonus {
    #[default]
    None,
    Endurance(u16),
    BodyResistance(u16),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Entry {
    pub bonus: Bonus,
    pub power: u16,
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
        self.0
            .iter()
            .position(|e| matches!(e.location,Location::Worn(s,_) if s==slot))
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

    pub fn give(bags: &mut [Self], from: usize, to: usize, index: usize) -> bool {
        if from == to {
            return false;
        }
        let entry = bags[from].0[index];
        let dest = &mut bags[to];
        let next = dest.0.len();
        dest.0.push(entry);
        if !dest.stow(next) {
            dest.0.pop();
            return false;
        }
        bags[from].0.remove(index);
        true
    }

    fn stow(&mut self, index: usize) -> bool {
        (0..WIDTH).any(|x| (0..HEIGHT).any(|y| self.place(index, (x, y))))
    }

    pub fn toggle(&mut self, index: usize) -> bool {
        match self.0[index].location {
            Location::Grid(_) => {
                let Some(slot) = self.0[index].slot else { return false };
                let count = if slot == Slot::Ring { RINGS } else { 1 };
                let Some(free) = (0..count).find(|&n| !self.0.iter().any(|e| e.location == Location::Worn(slot, n)))
                else {
                    return false;
                };
                self.0[index].location = Location::Worn(slot, free);
                true
            }
            Location::Worn(..) => self.stow(index),
        }
    }

    pub fn add(&mut self, id: u16, slot: Option<Slot>, pixels: Cell, cell: Cell) -> bool {
        // Native slots allow a small overhang (e.g. VII's 34px sword uses one column).
        let extent = |v: u32| ((v + 14) / STEP).max(1);
        let index = self.0.len();
        self.0.push(Entry {
            bonus: Bonus::None,
            power: 0,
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
    fn rings_fill_vacancies_without_shifting_other_fingers() {
        let mut bag = Pack::default();
        for j in 0..=RINGS {
            assert!(bag.add(1, Some(Slot::Ring), (30, 30), (1, 1)));
            assert_eq!(bag.toggle(j), j < RINGS);
        }
        assert!(bag.toggle(1));
        assert!(bag.toggle(RINGS));
        assert_eq!(bag.0[RINGS].location, Location::Worn(Slot::Ring, 1));
        assert_eq!(bag.0[2].location, Location::Worn(Slot::Ring, 2));
    }

    #[test]
    fn transfer_preserves_rolls_and_never_loses_items() {
        let mut bags = [Pack::default(), Pack::default()];
        assert!(bags[0].add(1, Some(Slot::Ring), (20, 20), (2, 1)));
        bags[0].0[0].bonus = Bonus::Endurance(1);
        assert!(bags[0].toggle(0));
        assert!(bags[1].add(2, None, (WIDTH * STEP, HEIGHT * STEP), (0, 0)));
        assert!(!Pack::give(&mut bags, 0, 1, 0));
        assert_eq!(bags[0].worn(Slot::Ring), Some(0));
        assert_eq!(bags[1].0.len(), 1);
        bags[1].0.clear();
        assert!(Pack::give(&mut bags, 0, 1, 0));
        assert!(bags[0].0.is_empty());
        assert_eq!(bags[1].hit((0, 0)), Some(0));
        assert_eq!(bags[1].0[0].bonus, Bonus::Endurance(1));
    }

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
