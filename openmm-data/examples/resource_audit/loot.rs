//! Static reward sources. Do not open a chest, consume RNG or edit a party.
use super::{BTreeMap, BTreeSet, Error, GameEvent, Index};
use openmm_data::{
    Actors, Assets, EvtFile,
    ddm::Ddm,
    dlv::Dlv,
    dobjlist::ObjectDescFlags,
    enums::EvtVariable,
    monsters::loot::DropRule,
    provider::monster::Summon,
    save::inventory::{chest, ground, rewards},
    utils::MapName,
};

#[derive(Default)]
pub struct Loot {
    // Pool names keep hundreds of repeated item sets out of the inventory.
    sources: BTreeMap<String, BTreeSet<String>>,
    pools: BTreeMap<String, Pool>,
    objects: BTreeMap<i16, BTreeSet<String>>,
}

impl Loot {
    fn fixed(&mut self, source: &str, id: u16) {
        if id != 0 {
            self.sources
                .entry(source.into())
                .or_default()
                .insert(format!("item/{id}"));
        }
    }

    fn random(&mut self, a: &Assets, source: &str, level: u8, kind: u8) -> Result<(), Box<dyn Error>> {
        let pool = format!("tier/{level}/kind/{kind}");
        self.sources.entry(source.into()).or_default().insert(pool.clone());
        if self.pools.contains_key(&pool) {
            return Ok(());
        }
        let items = a.data().items_table.as_ref().ok_or("missing items")?;
        let weights = a
            .lod()
            .item_weights(level)
            .ok_or_else(|| format!("{source}: invalid tier {level}"))?;
        let candidates: Vec<_> = weights
            .into_iter()
            .filter(|(id, _)| items.get(*id).is_some_and(|info| rewards::accepts(info, kind)))
            .collect();
        let first = items
            .items
            .iter()
            .filter(|item| item.id < 400 && rewards::accepts(item, kind))
            .map(|item| item.id)
            .min();
        let zero = rewards::treasure(a, level, kind, |_| 0);
        let mut outcomes = compare(&candidates, kind, first, zero);
        if level == 6 && kind == 0 {
            outcomes.ids.extend(400..430);
        }
        self.pools.insert(pool, outcomes);
        Ok(())
    }

    fn corpse(&mut self, a: &Assets, source: &str, rule: Option<DropRule>) -> Result<(), Box<dyn Error>> {
        match rule {
            Some(DropRule::Fixed(id)) => self.fixed(source, id),
            Some(DropRule::Random { level, kind, chance }) => {
                self.random(a, &format!("{source}/{chance}%"), level, kind)?
            }
            None => (),
        }
        Ok(())
    }

    pub fn scan(a: &Assets) -> Result<Self, Box<dyn Error>> {
        let mut loot = Self::default();
        let data = a.data();
        let items = data.items_table.as_ref().ok_or("missing items")?;
        let mut maps = vec!["global".to_owned()];
        maps.extend(
            a.files_in("games")
                .ok_or("missing games")?
                .into_iter()
                .map(|n| n.to_lowercase())
                .filter(|n| n.ends_with(".odm") || n.ends_with(".blv")),
        );
        for file in maps {
            let stem = file.split('.').next().unwrap();
            let evt = EvtFile::parse(a, stem)?;
            let mut opened = BTreeSet::new();
            for (id, steps) in evt.events {
                for step in steps {
                    let source = format!("evt/{stem}/{id}/{}", step.step);
                    match step.event {
                        GameEvent::OpenChest { id } => {
                            opened.insert(id);
                            loot.sources
                                .entry(source)
                                .or_default()
                                .insert(format!("chest/{stem}/{id}"));
                        }
                        GameEvent::GiveItem {
                            strength,
                            item_type,
                            item_id: 0,
                        } => loot.random(a, &source, strength, item_type)?,
                        GameEvent::GiveItem { item_id, .. } => loot.fixed(&source, u16::try_from(item_id)?),
                        GameEvent::Set {
                            var: EvtVariable::INVENTORY,
                            value,
                        }
                        | GameEvent::Add {
                            var: EvtVariable::INVENTORY,
                            value,
                        } if value > 0 => loot.fixed(&source, u16::try_from(value)?),
                        GameEvent::SummonObject { object_type, count, .. } if count > 0 => {
                            if let Some(obj) = data.projectiles.get(object_type as i16)
                                && !obj.flags.contains(ObjectDescFlags::NO_PICKUP)
                                && let Some(item) = items.items.iter().find(|i| i.sprite_index == object_type as u16)
                            {
                                loot.fixed(&source, item.id);
                                loot.objects
                                    .entry(object_type as i16)
                                    .or_default()
                                    .insert("evt-object".into());
                            }
                        }
                        GameEvent::SummonMonsters {
                            pool,
                            tier,
                            count,
                            x,
                            y,
                            z,
                        } if count > 0 => {
                            let group = Summon {
                                pool,
                                tier,
                                count,
                                position: [x, y, z],
                            }
                            .resolve(&file, a)?;
                            for actor in group.get_actors().iter().take(1) {
                                loot.corpse(
                                    a,
                                    &format!("summon/{stem}/{id}/{}", step.step),
                                    actor.combat.treasure.drop_rule(),
                                )?;
                            }
                        }
                        _ => (),
                    }
                }
            }
            if file == "global" {
                continue;
            }
            let map = MapName::try_from(file.as_str())?;
            let outdoors = map.is_outdoor();
            let ext = if outdoors { "ddm" } else { "dlv" };
            let delta = a.get_decompressed(format!("games/{stem}.{ext}"))?;
            let level = data.mapstats.get(&file).map_or(0, |m| m.treasure_level);
            for id in opened {
                let source = format!("chest/{stem}/{id}");
                loot.sources.entry(source.clone()).or_default();
                let slots = chest::authored_slots(&delta, outdoors, id).ok_or_else(|| format!("invalid {source}"))?;
                for marker in slots {
                    if let Some(tiers) = chest::treasure_tiers(marker, level) {
                        for tier in tiers {
                            loot.sources
                                .entry(source.clone())
                                .or_default()
                                .insert(format!("gold/{}", 197 + (tier - 1) / 2));
                            loot.random(a, &source, tier, 0)?;
                        }
                    } else if marker > 0 {
                        loot.fixed(&source, u16::try_from(marker)?);
                    } else {
                        eprintln!("Unsupported marker {marker} in {source}");
                    }
                }
            }
            for pickup in ground::pickups(a, None, &map).ok_or("invalid ground objects")? {
                loot.fixed(&format!("ground/{stem}/{}", pickup.slot), pickup.item.id());
                loot.objects
                    .entry(pickup.sprite)
                    .or_default()
                    .insert("ground-object".into());
            }
            let raw = if outdoors {
                Ddm::parse_from_data(&delta)?
            } else {
                Dlv::parse_actors(&delta)?
            };
            for actor in Actors::from_raw_actors(a, stem, &raw, None, data)?.get_actors() {
                loot.corpse(
                    a,
                    &format!("actor/{stem}/{}", actor.source_index),
                    actor.combat.treasure.drop_rule(),
                )?;
            }
            if let Some(info) = data.mapstats.get(&file) {
                for prefix in &info.monster_names {
                    for variant in 1..=3 {
                        if let Some(stats) = data.monsters.get(prefix, variant) {
                            loot.corpse(
                                a,
                                &format!("map-pool/{stem}/{}", stats.id),
                                stats.combat().treasure.drop_rule(),
                            )?;
                        }
                    }
                }
            }
        }
        Ok(loot)
    }

    pub fn annotate(&self, a: &Assets, index: &mut Index) {
        let items = a.data().items_table.as_ref().unwrap();
        let mut tags: BTreeMap<u16, BTreeSet<String>> = BTreeMap::new();
        for (source, targets) in &self.sources {
            let family = source.split('/').next().unwrap();
            for target in targets {
                if let Some(id) = target.strip_prefix("item/") {
                    tags.entry(id.parse().unwrap())
                        .or_default()
                        .insert(format!("{family}-fixed"));
                } else if let Some(gold) = target.strip_prefix("gold/") {
                    tags.entry(gold.parse().unwrap())
                        .or_default()
                        .insert("chest-gold".into());
                } else if let Some(pool) = self.pools.get(target) {
                    for id in &pool.ids {
                        tags.entry(*id).or_default().insert(format!("{family}-roll"));
                    }
                }
            }
        }
        for (&sprite, labels) in &self.objects {
            if let Some(obj) = a.data().projectiles.get(sprite) {
                for frame in obj.frames(&a.data().dsft) {
                    if let Some(name) = frame.projectile_sprite(false)
                        && let Some(row) = index.get_mut(&("sprites.lod".into(), name.to_lowercase()))
                    {
                        row.loot.extend(labels.iter().cloned());
                    }
                }
            }
        }
        for (id, labels) in tags {
            if let Some(item) = items.get(id)
                && let Some(row) = index.get_mut(&("icons.lod".into(), item.pic_file.to_lowercase()))
            {
                row.loot.extend(labels);
            }
        }
    }

    pub fn print(&self) {
        println!("source\tpossible_targets\tweighted_draws\tdifferent_draws\tonly_openmm\tonly_native_model");
        for (source, targets) in &self.sources {
            println!("{source}\t{}\t\t\t\t", super::joined(targets));
        }
        for (pool, result) in &self.pools {
            let ids = |set: &BTreeSet<u16>| set.iter().map(|id| format!("item/{id}")).collect::<Vec<_>>().join(" ");
            println!(
                "{pool}\t{}\t{}\t{}\t{}\t{}",
                ids(&result.ids),
                result.total,
                result.different,
                ids(&result.only_openmm),
                ids(&result.only_native)
            );
        }
    }
}

#[derive(Default)]
struct Pool {
    ids: BTreeSet<u16>,
    total: usize,
    different: usize,
    only_openmm: BTreeSet<u16>,
    only_native: BTreeSet<u16>,
}

// Isolate selection from eligibility. Compare the same category and weights.
// MM6 0x448A2B and 0x448A58 retain zero-weight matches and use >=.
// At 0x448B37 an unrestricted zero draw is explicitly item 1.
fn compare(weights: &[(u16, u16)], kind: u8, first: Option<u16>, zero: Option<u16>) -> Pool {
    let total = weights.iter().map(|&(_, w)| usize::from(w)).sum();
    let mut result = Pool {
        total,
        ..Default::default()
    };
    let mut native = BTreeSet::new();
    if total == 0 && kind != 0 {
        native.extend(first);
        result.ids.extend(zero);
    }
    for draw in 0..total {
        let open = if draw == 0 {
            zero
        } else {
            rewards::select_weighted(weights.iter().copied(), draw)
        };
        let mut sum = 0;
        let original = if draw == 0 {
            if kind == 0 { Some(1) } else { first }
        } else {
            weights.iter().find_map(|&(id, w)| {
                sum += usize::from(w);
                (sum >= draw).then_some(id)
            })
        };
        result.ids.extend(open);
        native.extend(original);
        result.different += usize::from(open != original);
    }
    result.only_openmm = result.ids.difference(&native).copied().collect();
    result.only_native = native.difference(&result.ids).copied().collect();
    result
}

#[test]
fn exact_boundaries_and_empty_category_are_distinct() {
    let weights = [(1, 2), (2, 1)];
    let free = compare(&weights, 0, Some(1), Some(1));
    assert_eq!((free.total, free.different), (3, 0));
    assert_eq!(free.ids, BTreeSet::from([1]));
    let empty = compare(&[], 41, Some(10), Some(10));
    assert_eq!(empty.ids, BTreeSet::from([10]));
    assert!(empty.only_native.is_empty());
    assert_eq!(compare(&[], 41, Some(10), None).only_native, BTreeSet::from([10]));
    assert!(compare(&[], 41, None, None).ids.is_empty());
}
