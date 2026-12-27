//! Preview inventory actions. Keep rolls and brewed strength on individual items.
use super::{Bonus, Inventory, Location, Pack, Slot};
use crate::shared::preview::hud::party::Member;

#[derive(Clone, Copy, serde::Deserialize)]
pub(super) enum Resource {
    Health,
    Mana,
}

#[derive(Default)]
pub(super) struct Owner {
    pub(super) skills: Vec<String>,
    hp: u16,
    sp: u16,
    max_hp: u16,
    max_sp: u16,
    learned: Vec<u16>,
}

impl Owner {
    pub(super) fn new(m: &Member) -> Self {
        Self {
            skills: m.skills.clone(),
            hp: m.hp,
            sp: m.sp,
            max_hp: m.hp,
            max_sp: m.sp,
            learned: vec![],
        }
    }

    fn restore(&mut self, kind: Resource, amount: u16) -> u16 {
        let (current, max) = match kind {
            Resource::Health => (&mut self.hp, self.max_hp),
            Resource::Mana => (&mut self.sp, self.max_sp),
        };
        let gain = amount.min(max.saturating_sub(*current));
        *current += gain;
        gain
    }
}

impl Inventory {
    pub(in super::super) fn add_roster(&mut self, count: usize) {
        self.packs.resize_with(self.packs.len() + count, Pack::default);
        self.owners.resize_with(self.packs.len(), Owner::default);
    }

    pub(in super::super) fn vitals(&self, i: usize) -> (u16, u16) {
        (self.owners[i].hp, self.owners[i].sp)
    }

    pub(in super::super) fn learned(&self, i: usize) -> impl Iterator<Item = &str> {
        self.owners[i].learned.iter().map(|id| self.items[id].name.as_str())
    }

    pub(in super::super) fn bonus(&self, i: usize) -> Bonus {
        // Each sampled party has one enchanted ring. Plain rings can occupy any finger.
        self.packs[i]
            .0
            .iter()
            .find(|e| matches!(e.location, Location::Worn(Slot::Ring, _)) && e.bonus != Bonus::None)
            .map_or(Bonus::None, |e| e.bonus)
    }

    pub(super) fn label(&self, i: usize, j: usize) -> String {
        let e = &self.packs[i].0[j];
        let name = &self.items[&e.id].name;
        match e.bonus {
            Bonus::Endurance(n) => format!("{name}  +{n} Endurance"),
            Bonus::BodyResistance(n) => format!("{name}  +{n} Body Resistance"),
            Bonus::None if e.power > 0 => format!("{name}  Power {}", e.power),
            Bonus::None => name.clone(),
        }
    }

    pub(in super::super) fn moving(&self) -> bool {
        self.held.or(self.drag).is_some()
    }

    pub(in super::super) fn handoff(&mut self, from: usize, to: usize, drink: bool) -> (bool, String) {
        let Some(j) = self.held.or(self.drag) else {
            return (false, String::new());
        };
        self.cancel();
        if drink {
            return self.drink(from, j, to);
        }
        let name = self.label(from, j);
        if Pack::give(&mut self.packs, from, to, j) {
            (true, format!("Gave {name}"))
        } else {
            (
                false,
                if from == to {
                    "Choose another character"
                } else {
                    "No room in that backpack"
                }
                .into(),
            )
        }
    }

    pub(super) fn mix(&mut self, i: usize, a: usize, b: usize) -> (bool, String) {
        let bag = &mut self.packs[i];
        let (reagent, bottle) = if bag.0[a].id == self.config.bottle {
            (b, a)
        } else {
            (a, b)
        };
        let Some(&(_, result, _)) = self
            .config
            .recipes
            .iter()
            .find(|r| r.0 == bag.0[reagent].id && bag.0[bottle].id == self.config.bottle)
        else {
            return (false, "Use a reagent and an empty bottle".into());
        };
        let base = self.items[&bag.0[reagent].id]
            .modifier
            .parse::<u16>()
            .unwrap_or_default();
        let power = base.saturating_add(u16::from(self.owners[i].skills.iter().any(|s| s == "Alchemy")));
        let potion = &self.items[&result];
        // Recompute the footprint before committing either ingredient.
        let mut next = Pack(bag.0.clone());
        let super::Location::Grid(cell) = next.0[bottle].location else {
            return (false, String::new());
        };
        next.0.remove(a.max(b));
        next.0.remove(a.min(b));
        if !next.add(result, None, self.images[&potion.icon].dimensions(), cell) {
            return (false, "No room for the potion".into());
        }
        next.0.last_mut().unwrap().power = power;
        *bag = next;
        (true, format!("Brewed {}  ·  Power {power}", potion.name))
    }

    fn drink(&mut self, i: usize, j: usize, to: usize) -> (bool, String) {
        let e = self.packs[i].0[j];
        let Some(&(_, _, kind)) = self.config.recipes.iter().find(|r| r.1 == e.id) else {
            return (false, "Select a potion to drink".into());
        };
        let gain = self.owners[to].restore(kind, self.config.base_restore.saturating_add(e.power));
        self.packs[i].0.remove(j);
        let unit = match kind {
            Resource::Health => "HP",
            Resource::Mana => "SP",
        };
        (true, format!("Drank {}  ·  +{gain} {unit}", self.items[&e.id].name))
    }

    pub(super) fn use_item(&mut self, i: usize, j: usize) -> (bool, String) {
        let id = self.packs[i].0[j].id;
        if self.config.recipes.iter().any(|r| r.1 == id) {
            return self.drink(i, j, i);
        }
        let Some((_, skill)) = self.config.books.iter().find(|b| b.0 == id) else {
            return (false, "Right-click the matching reagent or bottle".into());
        };
        let owner = &mut self.owners[i];
        if !owner.skills.contains(skill) {
            return (false, format!("Requires {skill}"));
        }
        if owner.learned.contains(&id) {
            return (false, "Spell already learned".into());
        }
        owner.learned.push(id);
        self.packs[i].0.remove(j);
        (true, format!("Learned {}", self.items[&id].name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::preview::hud::party::Layout;
    use openmm_data::games::{Game, Installation};

    #[test]
    fn restoration_clamps_and_leaves_other_pool_alone() {
        let mut owner = Owner {
            hp: 8,
            max_hp: 45,
            sp: 6,
            max_sp: 10,
            ..Default::default()
        };
        assert_eq!(owner.restore(Resource::Health, 11), 11);
        assert_eq!(owner.restore(Resource::Mana, 11), 4);
        assert_eq!((owner.hp, owner.sp), (19, 10));
    }

    #[test]
    fn installed_item_actions_follow_the_item() {
        for game in [Game::Mm7, Game::Mm8] {
            let root = game.root();
            if !root.is_dir() {
                continue;
            }
            let src = Installation::locate(game, &root).unwrap();
            let layout = Layout::read(game).unwrap();
            let mut inv = Inventory::read(&src, &src.open("icons").unwrap(), &layout).unwrap();
            let seven = game == Game::Mm7;
            let roll = if seven {
                Bonus::BodyResistance(1)
            } else {
                Bonus::Endurance(1)
            };
            if !seven {
                inv.add_roster(35);
            }
            assert!(inv.packs[0].toggle(0));
            assert_eq!(inv.bonus(0), roll);
            inv.drag = Some(0);
            assert!(inv.handoff(0, 1, false).0);
            assert_eq!(inv.bonus(0), Bonus::None);
            let j = inv.packs[1].0.len() - 1;
            assert_eq!(inv.packs[1].0[j].bonus, roll);
            inv.held = Some(j);
            assert!(inv.handoff(1, 0, false).0);
            let brewer = usize::from(seven);
            let before = inv.packs[brewer].0.clone();
            assert!(!inv.mix(brewer, 0, 1).0);
            assert_eq!(before, inv.packs[brewer].0);
            let n = before.len();
            let find = |id| before.iter().position(|e| e.id == id).unwrap();
            assert!(inv.mix(brewer, find(if seven { 205 } else { 200 }), find(220)).0);
            let potion = inv.packs[brewer].0.last().unwrap();
            assert_eq!(potion.id, if seven { 223 } else { 222 });
            assert_eq!(potion.power, 1);
            let target = if seven { 2 } else { 0 };
            inv.owners[target].sp = 0;
            inv.owners[target].hp = 1;
            inv.held = Some(n - 2);
            assert!(inv.handoff(brewer, target, true).0);
            assert_eq!(inv.vitals(target), if seven { (1, 11) } else { (12, 0) });
            assert_eq!(inv.packs[brewer].0.len(), n - 2);
            if seven {
                inv.held = Some(3);
                assert!(inv.handoff(3, 0, false).0);
                let book = inv.packs[0].0.len() - 1;
                assert!(!inv.use_item(0, book).0);
                assert_eq!(inv.packs[0].0[book].id, 401);
                assert!(inv.use_item(3, 3).0);
                assert_eq!(inv.learned(3).collect::<Vec<_>>(), ["Feather Fall"]);
            }
        }
    }
}
