//! Native Seer, town hall and arena dialogue. The caller validates the selected NPC topic.
use super::*;
use crate::mm6::game::{
    actors::{Actor, npc_dialogue::NpcProfile},
    map::coords::{mm6_position_to_bevy, mm6_to_bevy_yaw},
    player::{Player, PlayerSettings, party::creation::SplitMix64},
    save::actors::Origin,
};
use openmm_data::save::party::towns::{Arena, Bounty};

#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Town<'w, 's> {
    player: Query<'w, 's, &'static mut Transform, With<Player>>,
    settings: Option<Res<'w, PlayerSettings>>,
    actors: Query<'w, 's, (&'static Origin, &'static Actor)>,
    rng: Local<'s, Option<SplitMix64>>,
}

fn pay(save: &ActiveSave, vars: &mut GameVariables, assets: &GameAssets, amount: i32) {
    let (total, fee) = assets
        .data()
        .prof_table
        .as_ref()
        .map_or((amount, 0), |table| save.party.found_gold(amount, table));
    vars.gold = vars.gold.saturating_add(total - fee);
}

impl Town<'_, '_> {
    fn enter_ring(&mut self, world: &mut WorldState) {
        if let Ok(mut tf) = self.player.single_mut() {
            tf.translation = Vec3::from(mm6_position_to_bevy(3849, 5770, 1))
                + Vec3::Y * self.settings.as_ref().map_or(0., |s| s.eye_height);
            world.player.position = tf.translation;
            world.player.yaw = mm6_to_bevy_yaw(512);
            tf.rotation = Quat::from_rotation_y(world.player.yaw);
        }
    }

    /// True when the player is sent into the ring and the overlay must close.
    pub(super) fn visit(
        &mut self,
        id: u16,
        npc: &mut NpcProfile,
        house: Option<&HouseProfile>,
        world: &mut WorldState,
        save: &mut ActiveSave,
        party: &Party,
        assets: &GameAssets,
        clock: &GameTime,
    ) -> bool {
        let data = assets.data();
        let Some(db) = data.houses.as_ref() else { return false };
        let text = |id| assets.npctext().and_then(|t| t.get(id)).map(|row| row.text.clone());
        let rng = self.rng.get_or_insert_with(SplitMix64::seeded);
        let vars = &mut world.game_vars;
        npc.greeting_text = match id {
            41 => {
                if save.party.renew_pilgrimage(clock.ticks()) {
                    vars.clear_qbit(205);
                    vars.clear_qbit(206);
                }
                if vars.has_qbit(206) {
                    text(55)
                } else {
                    use Label::*;
                    let month = clock.calendar_date().1 as usize - 1;
                    let shrine = [
                        Might,
                        Intellect,
                        Personality,
                        Endurance,
                        Accuracy,
                        Speed,
                        Luck,
                        Fire,
                        Electricity,
                        Cold,
                        Poison,
                        Magic,
                    ][month];
                    text(54).map(|line| {
                        line.replacen("%s", data.text.street_word(415 + month as u16), 1)
                            .replace("%s", data.text.get(shrine).unwrap_or_default())
                    })
                }
            }
            45 => {
                if let Some(item) = save.party.lost_item(&db.services.lost_items, |bit| vars.has_qbit(bit)) {
                    if !super::super::scripting::progress::give(save, vars, party, assets, i32::from(item)) {
                        npc.greeting_text = data.text.get(Label::PackFull).map(str::to_owned);
                        return false;
                    }
                    let name = data
                        .items_table
                        .as_ref()
                        .and_then(|db| db.get(item))
                        .map_or("", |i| i.name.as_str());
                    text(176).map(|line| line.replace("%s", name))
                } else {
                    text(175)
                }
            }
            399 => {
                let Some(house) = house else { return false };
                let Some(answer) = save.party.bounty(house.id, clock.ticks(), || rng.next_u64()) else {
                    return false;
                };
                match answer {
                    Bounty::Gone => text(370),
                    Bounty::Hunt(kind) | Bounty::Paid(kind) => {
                        let Some(row) = data.monsters.by_monlist_id(kind - 1) else {
                            return false;
                        };
                        let level = i32::from(row.level);
                        let gold = level * 100;
                        let paid = matches!(answer, Bounty::Paid(_));
                        if paid {
                            vars.reputation = vars.reputation.saturating_add(level);
                            pay(save, vars, assets, gold);
                        }
                        text(if paid { 369 } else { 368 })
                            .map(|line| line.replace("%s", &row.display_name).replace("%lu", &gold.to_string()))
                    }
                }
            }
            400 if world.map.name.filename() == "zarena.blv" => {
                let Some(fight) = save.arena() else {
                    // Four temporary choices use GLOBAL.TXT, distinct from NPCDATA event numbers.
                    let labels = (578..582)
                        .map(|index| (index, data.text.street_word(index).to_owned()))
                        .collect();
                    npc.topics = labels;
                    npc.greeting_text = Some(data.text.street_word(574).to_owned());
                    return false;
                };
                if fight.claimed {
                    Some(data.text.street_word(582).to_owned())
                } else {
                    // A missing actor may still be queued for spawning. Only looted slots count as absent.
                    let cleared = (0..fight.opponents.len()).all(|slot| {
                        let key = Origin::Arena(slot);
                        self.actors.iter().find(|(origin, _)| **origin == key).map_or_else(
                            || {
                                save.actors_on(&world.map.name)
                                    .and_then(|rows| rows.get(&key))
                                    .is_some_and(|row| row.removed)
                            },
                            |(_, a)| a.hp <= 0,
                        )
                    });
                    if let Some(gold) = save.claim_arena(cleared) {
                        pay(save, vars, assets, gold);
                        Some(
                            data.text
                                .street_word(576)
                                .replace("%lu", &gold.to_string())
                                .replace("%d", &gold.to_string()),
                        )
                    } else {
                        self.enter_ring(world);
                        Some(data.text.street_word(577).to_owned())
                    }
                }
            }
            578..=581
                if world.map.name.filename() == "zarena.blv"
                    && save.arena().is_none()
                    && db.services.arena_positions.len() == 20 =>
            {
                let level = save
                    .party
                    .characters
                    .iter()
                    .map(|c| i32::from(c.level) + i32::from(c.level_bonus()) + i32::from(c.gear_bonuses().level))
                    .max()
                    .unwrap_or(1)
                    .max(1);
                if let Some(fight) = Arena::draw(
                    (id - 578) as u8,
                    level,
                    |kind| data.monsters.by_monlist_id(kind - 1).map_or(0, |row| row.level),
                    |count| rng.index(count),
                ) {
                    save.start_arena(fight);
                    self.enter_ring(world);
                    return true;
                }
                return false;
            }
            _ => return false,
        };
        false
    }
}
