//! EVT predicates and rewards that depend on the target's actual save records.
use crate::mm6::{
    assets::GameAssets,
    game::{
        player::party::{Party, class::Class},
        save::ActiveSave,
        state::{GameTime, WorldState, state::GameVariables, variables},
    },
};
use openmm_data::{enums::EvtVariable as V, evt::GameEvent, save::inventory::rewards::LootItem};

#[test]
#[ignore = "uses the installed GLOBAL.EVT and party records"]
fn chime_turn_in_removes_one_item_and_awards_the_whole_party() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let global = openmm_data::evt::EvtFile::parse(assets.assets(), "global").unwrap();
    let mut save = ActiveSave::from_file(crate::mm6::game::save::slots::new_game_template()).unwrap();
    save.party.start_campaign();
    let mut party = Party::default();
    let mut vars = GameVariables::default();
    vars.set_qbit(84);
    party.active = 2;
    assert!(give(&mut save, &mut vars, &party, &assets, 475));
    party.active_target = openmm_data::enums::EvtTargetCharacter::Party;
    let mut reward = false;
    for step in &global.events[&6] {
        match step.event {
            GameEvent::Compare {
                var: V::INVENTORY,
                value,
                jump_step,
            } => {
                assert!(compare(&vars, &party, &save, None, V::INVENTORY, value));
                assert_eq!(jump_step, 4);
                reward = true;
            }
            GameEvent::ForPartyMember { player } => {
                party.active_target = openmm_data::enums::EvtTargetCharacter::from_u8(player).unwrap()
            }
            GameEvent::Add { var, value } | GameEvent::Subtract { var, value } if reward => {
                if change(&mut vars, &mut party, &mut save, &assets, &step.event, None).is_none() {
                    if matches!(step.event, GameEvent::Add { .. }) {
                        variables::add_variable(&mut vars, &mut party, var, value)
                    } else {
                        variables::subtract_variable(&mut vars, &mut party, var, value)
                    }
                }
            }
            _ => {}
        }
    }
    assert_eq!(vars.item_count(475), 0);
    assert!(!vars.has_qbit(84));
    assert_eq!(vars.reputation, 50);
    assert_eq!(vars.gold, 5200);
    assert!(
        save.party
            .characters
            .iter()
            .all(|c| c.has_award(54) && c.experience == 10000 && !c.item_ids().any(|id| id == 475))
    );
    assert!(!compare(&vars, &party, &save, None, V::INVENTORY, 475));
    assert!(!compare(&vars, &party, &save, None, V::AWARDS, 53));
}
pub(super) fn compare(
    vars: &GameVariables,
    party: &Party,
    save: &ActiveSave,
    time: Option<&GameTime>,
    var: V,
    value: i32,
) -> bool {
    if let Some(days) = save
        .party
        .quest_days(var, time.map_or_else(|| save.party.ticks(), GameTime::ticks))
    {
        return days >= value;
    }
    match var {
        V::AC_BONUS | V::LEVEL_BONUS | V::AGE_BONUS => {
            let year = time.map_or(save.party.year, |clock| clock.calendar_date().0 as i32);
            party.target_indices(party.active_target).into_iter().any(|i| {
                save.party.characters[i]
                    .evt_bonus(var, year)
                    .is_some_and(|n| n >= value)
            })
        }
        // 0x4402cb..0x44031f dispatches to the same live attribute
        // accessors as master instructors. Base and bonus tests are separate.
        v if (V::CUR_MIGHT.0..=V::CUR_LUCK.0).contains(&v.0) => {
            let stat = usize::from(v.0 - V::CUR_MIGHT.0);
            let now = time.map_or_else(
                || save.party.ticks() / openmm_data::utils::time::TICKS_PER_MINUTE,
                GameTime::total_minutes,
            );
            party
                .target_indices(party.active_target)
                .into_iter()
                .any(|i| party.current_attributes(save, i, now)[stat] >= value)
        }
        V::HAS_FULL_HP | V::HAS_FULL_SP => party
            .target_indices(party.active_target)
            .into_iter()
            .any(|i| party.members[i].get_var(var) != 0),
        // 0x440338 tests presence directly. 0x440346 accepts a healthy
        // character unconditionally and compares other primary conditions by ID.
        V::COND_MAIN => party.target_indices(party.active_target).into_iter().any(|i| {
            let primary = party.members[i].get_var(var);
            primary == 17 || primary >= value
        }),
        v if (V::COND_CURSED.0..V::COND_MAIN.0).contains(&v.0) => party
            .target_indices(party.active_target)
            .into_iter()
            .any(|i| party.members[i].get_var(v) != 0),
        // 0x44032B compares the packed byte. The skipped Thievery slot
        // reaches 0x440195 with the dispatcher's initial value of -1.
        V::SKILL_THIEVERY => -1 >= value,
        v if v == V::BASE_LEVEL || v.is_skill() => party
            .target_indices(party.active_target)
            .into_iter()
            .any(|i| party.members[i].get_var(v) >= value),
        // All six dragon towers pass zero. This is a presence test, not a threshold.
        V::FLYING => {
            vars.flying
                && save
                    .party
                    .buff(
                        openmm_data::save::buffs::PartyBuff::Fly,
                        time.map_or_else(
                            || save.party.ticks() / openmm_data::utils::time::TICKS_PER_MINUTE,
                            GameTime::total_minutes,
                        ),
                    )
                    .is_some()
        }
        V::NPCS => save.npcs.iter().any(|n| n.id == value && n.hired),
        V::REPUTATION_IS => save.party.effective_reputation(&save.npcs, vars.reputation) == value,
        V::TOTAL_CIRCUS_PRIZE => save.party.circus_prize() >= value,
        V::HAS_NPC_PROFESSION => save.party.has_profession(&save.npcs, value),
        V::PLAYER_BITS | V::AWARDS | V::INVENTORY | V::CLASS_IS | V::SEX_IS | V::EXPERIENCE => party
            .target_indices(party.active_target)
            .into_iter()
            .any(|i| match var {
                V::PLAYER_BITS => save.party.characters[i].has_player_bit(value),
                V::AWARDS => u16::try_from(value).is_ok_and(|id| save.party.characters[i].has_award(id)),
                V::INVENTORY => save.party.characters[i]
                    .item_ids()
                    .chain(save.party.cursor_item())
                    .any(|id| i32::from(id) == value),
                V::EXPERIENCE => party.members[i].experience >= i64::from(value),
                _ => party.members[i].get_var(var) == value,
            }),
        V::HOUR_IS | V::DAY_OF_WEEK_IS | V::MONTH_IS | V::DAY_OF_YEAR_IS => {
            variables::get_variable(vars, party, time, var) == value
        }
        _ => variables::evaluate_compare(vars, party, time, var, value),
    }
}

/// A direct pickup and Telekinesis consume the same map object. Scripted
/// inventory awards use give() without triggering the world pickup rules.
pub(crate) fn take_ground_item(
    save: &mut ActiveSave,
    world: &mut WorldState,
    party: &Party,
    assets: &GameAssets,
    item: LootItem,
    slot: Option<usize>,
) -> bool {
    let id = item.id();
    if !transfer(save, &mut world.game_vars, party, assets, item) {
        return false;
    }
    world.game_vars.mark_quest_pickup(id);
    if let Some(slot) = slot {
        save.collect_ground_item(&world.map.name, slot);
    }
    true
}

pub(super) fn first_recipient(party: &Party) -> usize {
    match party.active_target {
        openmm_data::enums::EvtTargetCharacter::Party => party.active,
        _ => party.target_indices(party.active_target)[0],
    }
}

pub(crate) fn give(save: &mut ActiveSave, vars: &mut GameVariables, party: &Party, a: &GameAssets, value: i32) -> bool {
    let Ok(id) = u16::try_from(value) else { return false };
    transfer(save, vars, party, a, LootItem::Fixed(id))
}

fn transfer(save: &mut ActiveSave, vars: &mut GameVariables, party: &Party, a: &GameAssets, item: LootItem) -> bool {
    let first = first_recipient(party);
    let len = save.party.characters.len();
    for offset in 0..len {
        let member = &mut save.party.characters[(first + offset) % len];
        let received = match item {
            LootItem::Fixed(id) => member.receive_item(a.assets(), id),
            LootItem::Generated(_) => member.receive_loot(a.assets(), item),
        };
        if received {
            vars.give_item(item.id().into(), 1);
            return true;
        }
    }
    false
}
pub(super) fn take(save: &mut ActiveSave, vars: &mut GameVariables, party: &Party, id: i32) -> bool {
    let Ok(item) = u16::try_from(id) else { return false };
    for i in party.target_indices(party.active_target) {
        if save.party.characters[i].surrender(item) || save.party.surrender_cursor_item(item) {
            vars.remove_item(id, 1);
            return true;
        }
    }
    false
}
/// None delegates arithmetic to the shared variable handler. True requests feedback.
pub(super) fn change(
    vars: &mut GameVariables,
    party: &mut Party,
    save: &mut ActiveSave,
    assets: &GameAssets,
    event: &GameEvent,
    time: Option<&GameTime>,
) -> Option<bool> {
    let (GameEvent::Add { var, value } | GameEvent::Set { var, value } | GameEvent::Subtract { var, value }) = *event
    else {
        return None;
    };

    let now = time.map_or_else(
        || save.party.ticks() / openmm_data::utils::time::TICKS_PER_MINUTE,
        GameTime::total_minutes,
    );
    let subtract = matches!(event, GameEvent::Subtract { .. });
    let set = matches!(event, GameEvent::Set { .. });
    if (V::DAYS_COUNTER1.0..=V::DAYS_COUNTER6.0).contains(&var.0) {
        let ticks = if subtract {
            0
        } else {
            time.map_or_else(|| save.party.ticks(), GameTime::ticks)
        };
        save.party.set_quest_clock(var, ticks);
        return Some(false);
    }
    match var {
        V::AC_BONUS | V::LEVEL_BONUS | V::AGE_BONUS => {
            for i in party.target_indices(party.active_target) {
                let saved = &mut save.party.characters[i];
                saved.apply_evt_bonus(event);
                if matches!(var, V::LEVEL_BONUS | V::AGE_BONUS) {
                    party.members[i].refresh_maxima(assets.data().growth.as_ref(), saved, now);
                }
            }
            Some(false)
        }
        V::HP | V::SP | V::HAS_FULL_HP | V::HAS_FULL_SP => {
            for i in party.target_indices(party.active_target) {
                let saved = &mut save.party.characters[i];
                let member = &mut party.members[i];
                let (max_hp, max_sp) = assets
                    .data()
                    .growth
                    .as_ref()
                    .and_then(|g| g.live_maxima(saved, member.conditions, now))
                    .unwrap_or((member.max_hp, member.max_sp));
                member.max_hp = max_hp;
                member.max_sp = max_sp;
                saved.hp = i32::from(member.hp);
                saved.sp = i32::from(member.sp);
                saved.apply_evt_vitals(event, &mut member.conditions, now, max_hp, max_sp);
                member.hp = saved.hp as i16;
                member.sp = saved.sp as i16;
            }
            Some(false)
        }
        v if (V::COND_CURSED.0..=V::COND_MAIN.0).contains(&v.0) => {
            let ticks = time.map_or_else(|| save.party.ticks(), GameTime::ticks);
            for i in party.target_indices(party.active_target) {
                save.party.characters[i].apply_evt_condition(&mut party.members[i].conditions, v, subtract, ticks);
                party.members[i].refresh_maxima(assets.data().growth.as_ref(), &save.party.characters[i], now);
            }
            Some(false)
        }
        // All three write dispatch tables skip variable 0x54.
        V::SKILL_THIEVERY => Some(false),
        v if v.is_skill() => {
            let slot = v.skill_index()? as usize;
            let mut changed = false;
            for i in party.target_indices(party.active_target) {
                let member = &mut party.members[i];
                let saved = &mut save.party.characters[i];
                let next = openmm_data::evt::skill_change(event, member.skills[slot])?;
                changed |= next != member.skills[slot];
                member.skills[slot] = next;
                saved.skills[slot] = next;
                if matches!(v, V::SKILL_BODY_BUILDING | V::SKILL_MEDITATION) {
                    member.refresh_maxima(assets.data().growth.as_ref(), saved, now);
                }
            }
            Some(changed)
        }
        V::PLAYER_BITS => {
            for i in party.target_indices(party.active_target) {
                save.party.characters[i].set_player_bit(value, !subtract);
            }
            Some(false)
        }
        V::INVENTORY => Some(if subtract {
            take(save, vars, party, value)
        } else {
            give(save, vars, party, assets, value)
        }),
        V::NPCS => {
            let Some(npc) = save.npcs.iter_mut().find(|npc| npc.id == value) else {
                return Some(false);
            };
            if npc.hired == subtract {
                if !subtract {
                    npc.location = vars.npc_locations.get(&value).copied().unwrap_or(npc.location);
                }
                npc.hired = !subtract;
                vars.npc_locations
                    .insert(value, if npc.hired { 0 } else { npc.location });
            }
            vars.sync_followers(save);
            Some(false)
        }
        // MM6.exe 0x44217E clears every matching NPCData flag and both
        // paid records of that profession, including generated followers.
        V::HAS_NPC_PROFESSION if subtract && value > 0 => {
            for npc in save.npcs.iter_mut().filter(|npc| npc.hired && npc.profession == value) {
                npc.hired = false;
                vars.npc_locations.insert(npc.id, npc.location);
            }
            for (slot, hire) in vars.hires.iter_mut().enumerate() {
                if save
                    .party
                    .hireling(slot)
                    .is_some_and(|h| i32::from(h.profession) == value)
                {
                    save.party.dismiss(slot);
                    *hire = None;
                }
            }
            vars.sync_followers(save);
            Some(false)
        }
        V::QBITS => {
            let changed = vars.has_qbit(value) == subtract;
            if value > 0 {
                if subtract {
                    vars.clear_qbit(value)
                } else {
                    vars.set_qbit(value)
                }
            }
            Some(value > 0 && changed && assets.quests().journal_text(value as u16).is_some())
        }
        V::AWARDS | V::CLASS_IS | V::EXPERIENCE => {
            let mut changed = false;
            for i in party.target_indices(party.active_target) {
                let c = &mut save.party.characters[i];
                let member = &mut party.members[i];
                match var {
                    V::AWARDS => {
                        if let Ok(id) = u16::try_from(value) {
                            changed |= c.update_award(id, !subtract)
                        }
                    }
                    V::CLASS_IS => {
                        if let Some(class) = u8::try_from(value).ok().and_then(Class::from_id) {
                            changed |= c.class != class.id();
                            c.class = class.id();
                            member.class = class;
                            member.refresh_maxima(assets.data().growth.as_ref(), c, now);
                        }
                    }
                    _ => {
                        let xp = i64::from(value);
                        member.experience = if set {
                            xp.max(0)
                        } else if subtract {
                            member.experience.saturating_sub(xp).max(0)
                        } else {
                            openmm_data::assets::monsters::combat::rewarded_experience(member.experience, xp)
                        };
                        c.experience = member.experience;
                        changed |= value > 0;
                    }
                }
            }
            Some(changed && !subtract)
        }
        _ => None,
    }
}

#[test]
#[ignore = "uses the installed MM6 party template"]
fn evt_skill_changes_follow_target_and_saved_slot() {
    use openmm_data::enums::EvtTargetCharacter;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::from_file(crate::mm6::game::save::slots::new_game_template()).unwrap();
    let mut party = Party::default();
    let mut vars = GameVariables::default();
    party.active_target = EvtTargetCharacter::Player2;
    let before = save.party.characters[0].skills;
    for (var, slot) in [(V::SKILL_DISARM_TRAP, 29), (V::SKILL_LEARNING, 30)] {
        party.members[1].skills[slot] = 1;
        let event = GameEvent::Set { var, value: 0x45 };
        assert_eq!(
            change(&mut vars, &mut party, &mut save, &assets, &event, None),
            Some(true)
        );
        assert_eq!(save.party.characters[1].skills[slot], 0x45);
        assert!(compare(&vars, &party, &save, None, var, 0x44));
        assert!(!compare(&vars, &party, &save, None, var, 0x46));
    }
    assert_eq!(save.party.characters[0].skills, before);
    let var = V::SKILL_THIEVERY;
    let before = save.party.characters[1].skills;
    assert_eq!(
        change(
            &mut vars,
            &mut party,
            &mut save,
            &assets,
            &GameEvent::Add { var, value: 1 },
            None
        ),
        Some(false)
    );
    assert_eq!(save.party.characters[1].skills, before);
    assert!(!compare(&vars, &party, &save, None, var, 0));
}

#[test]
#[ignore = "uses the installed item footprints and party template"]
fn only_picking_up_a_proof_marks_its_quest_bit() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    save.finish_creation(&assets, true).unwrap();
    let party = Party::default();
    let mut world = WorldState::default();
    assert!(give(&mut save, &mut world.game_vars, &party, &assets, 455));
    assert!(take_ground_item(
        &mut save,
        &mut world,
        &party,
        &assets,
        LootItem::Fixed(481),
        None
    ));
    assert!(!world.game_vars.has_qbit(184) && !world.game_vars.has_qbit(185));
    assert!(take_ground_item(
        &mut save,
        &mut world,
        &party,
        &assets,
        LootItem::Fixed(506),
        None
    ));
    assert!(world.game_vars.has_qbit(184) && !world.game_vars.has_qbit(185));
    assert_eq!(world.game_vars.item_count(506), 1);
}
