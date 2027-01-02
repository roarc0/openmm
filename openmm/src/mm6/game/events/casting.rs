//! Player spell requests are distinct from map EVT traps, which have no player caster.
#[cfg(test)]
mod checks;
mod control;
#[cfg(test)]
mod effect_tests;
pub(crate) mod impact;
pub(crate) mod reanimate;
mod telekinesis;
use super::reactions::{Kind, PortraitEffect, Reaction};
#[cfg(test)]
use crate::mm6::game::{actors::KillActorEvent, sound::effects::PlayUiSoundEvent};
use crate::mm6::{
    assets::GameAssets,
    game::{
        actors::{Actor, damage::PartyHit, target::CombatTargets},
        player::party::{Party, creation::SplitMix64, member::PartyMember},
        save::ActiveSave,
        sound::effects::Feedback,
        state::GameTime,
        ui::UiState,
    },
    screens::{
        FeedbackSound,
        runtime::{ScreenActions, ScreenLayers},
    },
};
use bevy::prelude::*;
use openmm_data::{
    assets::{
        global_text::Label,
        spells::casting::{CAST_REACTION, Effect, FAILURE_REACTION, healing_touch, shared_life},
    },
    save::{buffs::PartyBuff, character::SaveCharacter},
};

#[test]
fn targeted_healing_clamps_and_clears_unconsciousness_only() {
    let mut party = Party::default();
    let m = &mut party.members[1];
    let mut saved = SaveCharacter::parse(&[0; openmm_data::save::character::CHARACTER_SIZE]);
    m.hp = -1;
    m.max_hp = 8;
    m.conditions = (1 << 13) | 1;
    heal(m, &mut saved, 10);
    assert_eq!((m.hp, saved.hp, m.conditions), (8, 8, 1));
    m.hp = 0;
    m.conditions = 1 << 14;
    heal(m, &mut saved, 10);
    assert_eq!(m.hp, 0);
}

#[derive(Message, Clone, Copy)]
pub(crate) enum Command {
    Begin {
        caster: usize,
        id: usize,
    },
    Target(usize),
    Wand {
        caster: usize,
        id: usize,
        clicked: Option<Entity>,
    },
    Scroll {
        owner: usize,
        item: openmm_data::save::inventory::equipment::InspectedItem,
        target: usize,
    },
}
pub(crate) fn heal(member: &mut PartyMember, saved: &mut SaveCharacter, amount: i16) {
    if member.hp >= member.max_hp || !SaveCharacter::can_receive_healing(member.conditions) {
        return;
    }
    member.hp = member.hp.saturating_add(amount).min(member.max_hp);
    saved.hp = i32::from(member.hp);
    if member.hp > 0 {
        saved.wake_from_unconsciousness(&mut member.conditions);
    }
}

pub(crate) fn handle(
    mut commands: MessageReader<Command>,
    mut pending: Local<Option<(usize, usize)>>,
    mut party: ResMut<Party>,
    mut save: ResMut<ActiveSave>,
    assets: Res<GameAssets>,
    (layers, turn): (Res<ScreenLayers>, crate::mm6::game::player::party::turns::TurnInput),
    mut actions: MessageWriter<ScreenActions>,
    mut ui: ResMut<UiState>,
    time: Res<Time>,
    clock: Res<GameTime>,
    indoor: Option<Res<crate::mm6::prepare::loading::PreparedIndoorWorld>>,
    (mut reactions, mut portraits): (MessageWriter<Reaction>, Option<MessageWriter<PortraitEffect>>),
    mut sounds: Feedback,
    mut effects: ParamSet<(
        impact::Impact,
        reanimate::Reanimate,
        super::travel::Travel,
        telekinesis::Reach,
    )>,
    mut item: super::item_magic::ItemMagic,
    (mut world, mut last_minute): (Option<ResMut<crate::mm6::game::state::WorldState>>, Local<Option<u64>>),
) {
    let data = assets.data();
    let now = clock.total_minutes();
    // Do not replay a previous session's dawn when loading a different campaign.
    if save.is_added() || clock.is_added() {
        *last_minute = None;
    }
    if *last_minute != Some(now) {
        let previous = last_minute.replace(now).unwrap_or(now);
        for (i, saved) in save.party.characters.iter_mut().enumerate() {
            // The 03:00 update at 0x4881c4 clears both counters at 0x4883d8.
            if openmm_data::save::rest::fatigue::next_check(previous) <= now {
                saved.reset_daily_spells();
            }
            if openmm_data::save::buffs::Personal::STATS
                .into_iter()
                .any(|kind| saved.personal(kind, now) != saved.personal(kind, previous))
            {
                party.members[i].refresh_maxima(data.growth.as_ref(), saved, now);
            }
            if saved.expire_haste(now) {
                let m = &mut party.members[i];
                m.conditions |= 2;
                saved.sync_conditions(m.conditions, now);
                m.refresh_maxima(data.growth.as_ref(), saved, now);
            }
        }
    }
    if crate::mm6::game::actors::combat_active(ui.mode, layers.top_modal_id())
        && let Some(damage) = save.advance_armageddon(time.delta())
    {
        let mut rng = SplitMix64::seeded();
        effects.p0().armageddon(damage, &clock, &mut rng);
        for i in 0..party.members.len() {
            if SaveCharacter::can_receive_healing(party.members[i].conditions) {
                let amount = save
                    .party
                    .resist_spell(&save.npcs, i, now, data.growth.as_ref(), "Magic", damage, || {
                        rng.next_u64()
                    });
                if amount > 0 {
                    reactions.write(crate::mm6::game::actors::damage::wound(
                        &mut party,
                        &mut save,
                        i,
                        amount,
                        clock.ticks(),
                    ));
                }
            }
        }
    }
    for &command in commands.read() {
        let mode = ui.mode;
        let mut status = |key| {
            if matches!(key, Label::SpellFailed | Label::NotEnoughMana) {
                sounds.play(FeedbackSound::SpellFailed);
            }
            ui.footer
                .set_status(data.text.get(key).unwrap_or_default(), 2., time.elapsed_secs_f64())
        };
        let mut scroll = None;
        let (caster, id, target) = match command {
            Command::Scroll { owner, item, target }
                if owner == party.active
                    && target < party.members.len()
                    && (200..=298).contains(&item.id)
                    && !matches!(item.id, 228 | 278)
                    && !item.broken()
                    && save.party.inspect_cursor() == Some(item) =>
            {
                scroll = Some(item);
                (owner, usize::from(item.id) - 199, Some(target))
            }
            Command::Scroll { .. } => {
                status(Label::SpellFailed);
                continue;
            }
            Command::Wand { caster, id, .. } => (caster, id, None),
            Command::Begin { caster, id } => (caster, id, None),
            Command::Target(i) if i < party.members.len() && layers.top_modal_id() == Some("spell_target") => {
                let Some((caster, id)) = pending.take() else { continue };
                actions.write(ScreenActions {
                    actions: vec![r#"HideScreen("spell_target")"#.into()],
                });
                (caster, id, Some(i))
            }
            _ => continue,
        };
        if caster != party.active || !party.capable(caster) || turn.blocked(mode, &party, &save) {
            status(Label::SpellFailed);
            continue;
        }
        let saved = &save.party.characters[caster];
        let wand = matches!(command, Command::Wand { .. });
        let clicked = match command {
            Command::Wand { clicked, .. } => clicked,
            _ => None,
        };
        let prepared = if wand {
            if !crate::mm6::game::actors::combat_active(mode, layers.top_modal_id())
                || data.items_table.as_ref().and_then(|db| saved.wand_spell(db)) != Some(id)
            {
                continue;
            }
            data.casting.prepare_wand(id)
        } else if scroll.is_some() {
            data.casting.prepare_scroll(id)
        } else {
            data.casting.prepare_party(&save.party, &save.npcs, caster, id, now)
        };
        let Some(mut cast) = prepared else {
            status(Label::SpellFailed);
            continue;
        };
        if saved.recovery_delay > 0 {
            status(Label::SpellFailed);
            continue;
        }
        if party.members[caster].sp < cast.cost {
            status(Label::NotEnoughMana);
            continue;
        }
        let Some(effect) = cast.effect else {
            reactions.write(Reaction {
                member: caster,
                kind: Kind::Animation(FAILURE_REACTION),
            });
            status(Label::SpellFailed);
            continue;
        };
        let target = target.filter(|_| effect.needs_portrait());
        let mut close = Vec::new();
        if scroll.is_some() && layers.top_modal_id() == Some("chdetails") {
            close.push(r#"HideScreen("chdetails")"#.into());
        }
        if layers.top_modal_id() == Some("spellbook") {
            close.push(r#"HideScreen("spellbook")"#.into())
        }
        if effect.needs_portrait() && target.is_none() {
            *pending = Some((caster, id));
            close.push(r#"ShowScreen("spell_target")"#.into());
            actions.write(ScreenActions { actions: close });
            status(Label::SelectTarget);
            break;
        }
        let mut rng = SplitMix64::seeded();
        let Some(spell) = data.spells_table.as_ref().and_then(|t| t.get(id as u16)) else {
            continue;
        };
        let mut report = spell.name.clone();
        let mut picked_up = false;
        let cursed = cast.fails_curse(party.members[caster].conditions, || rng.next_u64());
        let mut spent_without_effect = false;
        match effect {
            _ if cursed => spent_without_effect = true,
            Effect::Telekinesis => {
                let Some(target) = world
                    .as_deref_mut()
                    .and_then(|w| effects.p3().activate(w, &mut save, &party, &assets))
                else {
                    status(Label::NoTarget);
                    continue;
                };
                picked_up = matches!(target, telekinesis::Target::Item);
            }
            Effect::Reanimate { level, rank } => {
                if !effects.p1().cast(level, rank, &clock) {
                    status(Label::NoTarget);
                    continue;
                }
            }
            Effect::Armageddon { damage, limit } => {
                if indoor.is_some() || !save.begin_armageddon(caster, limit, damage) {
                    status(Label::SpellFailed);
                    continue;
                }
                effects.p0().raise_rocks();
            }
            Effect::Travel { id, level, rank } | Effect::Item { id, level, rank } => {
                let done = if matches!(effect, Effect::Item { .. }) {
                    let Some(world) = world.as_mut() else {
                        continue;
                    };
                    item.cast(
                        id,
                        level,
                        rank,
                        &mut party,
                        &mut save,
                        &assets,
                        &mut close,
                        &mut world.game_vars,
                    )
                } else {
                    effects.p2().cast(
                        id,
                        level,
                        rank,
                        &mut party,
                        &mut save,
                        &clock,
                        indoor.is_some(),
                        scroll,
                        &assets,
                        &mut close,
                    )
                };
                if !done {
                    if close.iter().any(|a: &String| a.contains("ShowScreen")) {
                        actions.write(ScreenActions { actions: close });
                        break;
                    }
                    status(Label::SpellFailed);
                    continue;
                }
            }
            Effect::Control { id, level, rank } => {
                if !effects.p0().control(id, level, rank, clicked, &clock, &mut rng) {
                    status(Label::NoTarget);
                    continue;
                }
            }
            Effect::Boon(boon) => {
                boon.apply(
                    &mut save.party,
                    target,
                    party.members.each_ref().map(|m| m.conditions),
                    now,
                );
                for (m, c) in party.members.iter_mut().zip(&save.party.characters) {
                    m.refresh_maxima(data.growth.as_ref(), c, now);
                }
            }
            Effect::Food(days) => {
                let Some(world) = world.as_mut() else {
                    continue;
                };
                // 0x428656 pays mana before the supply check. The failure
                // path at 0x428682 still reaches the common recovery code.
                if world.game_vars.food > days {
                    spent_without_effect = true;
                } else {
                    world.game_vars.food = days;
                    save.party.food = days;
                }
            }
            Effect::Intervention { limit } => {
                if !matches!(clock.hour(), 5 | 20) || !save.party.characters[caster].can_intervene(limit) {
                    status(Label::SpellFailed);
                    continue;
                }
                for (m, c) in party.members.iter_mut().zip(&mut save.party.characters) {
                    m.conditions = 0;
                    c.clear_conditions();
                    // 0x429069 and 0x429078 query the healthy character's maxima.
                    if let Some((hp, sp)) = data.growth.as_ref().and_then(|g| g.live_maxima(c, 0, now)) {
                        m.max_hp = hp;
                        m.max_sp = sp;
                    }
                    m.hp = m.max_hp;
                    m.sp = m.max_sp;
                    c.hp = i32::from(m.hp);
                    c.sp = i32::from(m.sp);
                }
                // Aging can change the caster's attributes, so apply it last.
                save.party.characters[caster].use_intervention(limit);
            }
            Effect::ShareLife(bonus) => {
                let result = shared_life(party.members.each_ref().map(|m| (m.hp, m.max_hp, m.conditions)), bonus);
                for (i, hp) in result.into_iter().enumerate() {
                    party.members[i].hp = hp;
                    save.party.characters[i].hp = i32::from(hp);
                }
            }
            Effect::Buff { kind, minutes, mastery } => {
                if kind == PartyBuff::WaterWalk && indoor.is_some() {
                    status(Label::SpellFailed);
                    continue;
                }
                save.party.grant_buff(kind, mastery, now + minutes, caster);
            }
            Effect::Attack(attack) => {
                if !attack.allowed(indoor.is_some(), clock.hour()) {
                    status(Label::SpellFailed);
                    continue;
                }
                let Some(text) = effects.p0().apply(
                    attack,
                    spell,
                    clicked,
                    &mut party,
                    &mut save,
                    data,
                    &clock,
                    &mut rng,
                    &mut reactions,
                ) else {
                    status(Label::NoTarget);
                    continue;
                };
                report = text;
            }
            _ => {
                for (i, (member, saved)) in party.members.iter_mut().zip(&mut save.party.characters).enumerate() {
                    if target.is_some_and(|t| t != i) {
                        continue;
                    }
                    match effect {
                        Effect::Heal { amount, .. } => heal(member, saved, amount),
                        Effect::HealingTouch { minimum } => {
                            heal(member, saved, healing_touch(minimum, || rng.next_u64()))
                        }
                        Effect::Cure { mask, minutes, .. } => {
                            let affected = member.conditions & mask != 0;
                            // VI 0x4270BA, 0x427329 and 0x427AB0 check before the cure age limit.
                            if affected && matches!(id, 53 | 55 | 64) && member.conditions & 2 == 0 {
                                reactions.write(Reaction {
                                    member: i,
                                    kind: Kind::Animation(25),
                                });
                            }
                            saved.cure_at_tick(&mut member.conditions, mask, clock.ticks(), minutes);
                            if affected && matches!(id, 53 | 55 | 64) {
                                // 0x427B19 refreshes weakness even when the timed cure failed.
                                saved.apply_evt_condition(
                                    &mut member.conditions,
                                    openmm_data::enums::EvtVariable::COND_WEAK,
                                    false,
                                    clock.ticks(),
                                );
                                if id != 64
                                    && member.conditions & mask == 0
                                    && SaveCharacter::can_receive_healing(member.conditions)
                                {
                                    member.hp = 1;
                                    saved.hp = 1;
                                    saved.wake_from_unconsciousness(&mut member.conditions);
                                }
                            }
                            if affected {
                                member.refresh_maxima(data.growth.as_ref(), saved, now);
                            }
                        }
                        _ => unreachable!(),
                    }
                }
            }
        }
        if let Some(item) = scroll {
            save.party.consume_held(item);
            if let Some(w) = world.as_deref_mut() {
                w.game_vars.remove_item(item.id.into(), 1);
            }
        }
        if wand
            && let Some(db) = data.items_table.as_ref()
            && let Some(removed) = save.party.characters[caster].spend_charge(db)
            && let Some(w) = world.as_deref_mut()
        {
            w.game_vars.remove_item(removed.into(), 1);
        }
        if cursed || id != 88 {
            party.members[caster].sp -= cast.cost;
        }
        let saved = &mut save.party.characters[caster];
        saved.sp = i32::from(party.members[caster].sp);
        saved.recovery_delay = if mode == crate::mm6::game::ui::UiMode::TurnBattle {
            cast.recovery.max(30)
        } else {
            openmm_data::save::character::realtime_recovery(cast.recovery)
        };
        if !close.is_empty() {
            actions.write(ScreenActions { actions: close });
        }
        if spent_without_effect {
            reactions.write(Reaction {
                member: caster,
                kind: Kind::Animation(FAILURE_REACTION),
            });
            status(Label::SpellFailed);
            break;
        }
        if let Some(sparkle) = openmm_data::assets::portraits::Sparkle::for_spell(id)
            && let Some(writer) = portraits.as_mut()
        {
            for member in 0..party.members.len() {
                if target.is_none_or(|selected| selected == member) {
                    writer.write(PortraitEffect { member, sparkle });
                }
            }
        }
        if picked_up {
            sounds.play(FeedbackSound::ItemPickedUp);
        }
        sounds.play_id((cast.sound != 0).then_some(cast.sound));
        reactions.write(Reaction {
            member: caster,
            kind: Kind::Animation(CAST_REACTION),
        });
        ui.footer.set_status(&report, 2., time.elapsed_secs_f64());
        break;
    }
}

#[test]
#[ignore = "requires installed MM6"]
fn casting_validates_mana_recovery_and_target_before_charging() {
    use crate::mm6::{
        game::save::slots::new_game_template,
        screens::{Screen, ScreenKind},
        system::config::GameConfig,
    };
    let mut save = ActiveSave::from_file(new_game_template()).unwrap();
    let caster = &mut save.party.characters[0];
    caster.skills[12] = 3;
    caster.skills[16] = 1;
    caster.skills[18] = 2;
    caster.initialize_spells();
    caster.recovery_delay = 0;
    caster.sp = 0;
    let mut party = Party::default();
    party.members[0].sp = 0;
    party.members[2].conditions = 2;
    let mut app = App::new();
    app.insert_resource(GameAssets::new(openmm_data::get_data_path().into()).unwrap())
        .insert_resource(party)
        .insert_resource(save)
        .insert_resource(GameConfig::default())
        .init_resource::<UiState>()
        .init_resource::<ScreenLayers>()
        .init_resource::<Time>()
        .init_resource::<GameTime>()
        .add_message::<Command>()
        .add_message::<ScreenActions>()
        .add_message::<Reaction>()
        .add_message::<PortraitEffect>()
        .add_message::<PlayUiSoundEvent>()
        .add_message::<KillActorEvent>()
        .add_systems(Update, handle);
    let begin = Command::Begin { caster: 0, id: 1 };
    app.world_mut().write_message(begin);
    app.update();
    assert!(
        app.world()
            .resource::<ActiveSave>()
            .party
            .buff(PartyBuff::Torch, 0)
            .is_none()
    );
    app.world_mut().resource_mut::<Party>().members[0].sp = 3;
    // No target can be picked without a visible hostile.
    app.world_mut().write_message(Command::Begin { caster: 0, id: 45 });
    app.update();
    assert_eq!(app.world().resource::<Party>().members[0].sp, 3);
    assert_eq!(
        app.world().resource::<ActiveSave>().party.characters[0].recovery_delay,
        0
    );
    app.world_mut().write_message(begin);
    app.update();
    let world = app.world_mut();
    let start = world.resource::<GameTime>().total_minutes();
    let saved = &world.resource::<ActiveSave>().party;
    assert_eq!(saved.buff(PartyBuff::Torch, start + 179).unwrap().power, 2);
    assert!(saved.buff(PartyBuff::Torch, start + 180).is_none());
    assert_eq!(world.resource::<ActiveSave>().party.characters[0].recovery_delay, 128);
    assert_eq!(
        world
            .resource_mut::<Messages<PlayUiSoundEvent>>()
            .drain()
            .next()
            .unwrap()
            .sound_id,
        10000
    );
    world.write_message(begin);
    app.update();
    assert_eq!(app.world().resource::<Party>().members[0].sp, 2);
    app.world_mut().resource_mut::<ActiveSave>().party.characters[0].recovery_delay = 0;
    app.world_mut().write_message(Command::Begin { caster: 0, id: 67 });
    app.update();
    assert_eq!(app.world().resource::<Party>().members[0].sp, 2);
    let mut layers = app.world_mut().resource_mut::<ScreenLayers>();
    let mut screen = Screen::new("spell_target");
    screen.kind = ScreenKind::Modal;
    layers.screens.insert("spell_target".into(), screen);
    layers.order.push("spell_target".into());
    app.world_mut().write_message(Command::Target(2));
    app.update();
    let portraits: Vec<_> = app
        .world_mut()
        .resource_mut::<Messages<PortraitEffect>>()
        .drain()
        .map(|event| (event.member, event.sparkle))
        .collect();
    assert_eq!(portraits, [(2, openmm_data::assets::portraits::Sparkle::Temporary)]);
    assert_eq!(app.world().resource::<Party>().members[2].conditions, 0);
    assert_eq!(app.world().resource::<ActiveSave>().party.characters[0].sp, 1);
}

#[cfg(test)]
pub(crate) fn learned_spell(skill: usize, book: u16, spell: usize, sp: i16) -> App {
    use crate::mm6::game::save::slots::new_game_template;
    use openmm_data::save::character::CHARACTER_SIZE;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::from_file(new_game_template()).unwrap();
    let mut caster = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
    caster.skills[skill] = 3;
    caster.hp = 10;
    caster.sp = i32::from(sp);
    assert!(caster.receive_item(assets.assets(), book));
    assert_eq!(
        caster
            .read_book(
                caster.pack_item(0).unwrap(),
                assets.data().items_table.as_ref().unwrap()
            )
            .unwrap(),
        spell
    );
    save.party.characters[0] = caster;
    let mut party = Party::default();
    party.members[0].sp = sp;
    party.members[0].hp = 10;
    let mut app = App::new();
    app.insert_resource(assets)
        .insert_resource(save)
        .insert_resource(party)
        .init_resource::<crate::system::config::GameConfig>()
        .init_resource::<UiState>()
        .init_resource::<ScreenLayers>()
        .init_resource::<Time>()
        .init_resource::<GameTime>()
        .add_message::<Command>()
        .add_message::<ScreenActions>()
        .add_message::<Reaction>()
        .add_message::<PlayUiSoundEvent>()
        .add_message::<KillActorEvent>()
        .add_systems(Update, handle);
    app
}

#[test]
#[ignore = "uses the installed Flame Arrow book, spell and projectile tables"]
fn a_learned_bolt_can_fire_into_empty_space() {
    use crate::mm6::game::{actors::projectile::Flight, player::Player};
    let mut app = learned_spell(12, 301, 2, 20);
    app.world_mut().spawn((Player, Transform::default()));
    app.world_mut().write_message(Command::Begin { caster: 0, id: 2 });
    app.update();
    let w = app.world_mut();
    assert_eq!(w.query::<&Flight>().iter(w).count(), 1);
    assert!(w.resource::<ActiveSave>().party.characters[0].recovery_delay > 0);
    assert!(w.resource::<Party>().members[0].sp < 20);
}

#[test]
#[ignore = "installed MM6 Telekinesis book and item data"]
fn telekinesis_collects_only_the_nearest_visible_drop() {
    use crate::mm6::game::{actors::projectile::DropItem, player::PlayerCamera, state::WorldState};
    let mut app = learned_spell(17, 365, 66, 50);
    app.init_resource::<WorldState>();
    let camera = app.world_mut().spawn((PlayerCamera, GlobalTransform::IDENTITY)).id();
    let mut ring = [0u8; 28];
    ring[0] = 120;
    ring[4] = 1;
    ring[8] = 3;
    let mut drop_at = |distance: f32| {
        app.world_mut()
            .spawn((
                DropItem {
                    slot: Some(38),
                    item: openmm_data::save::inventory::rewards::LootItem::Generated(ring),
                    radius: 16.,
                },
                GlobalTransform::from_translation(Vec3::NEG_Z * distance),
            ))
            .id()
    };
    let far = drop_at(1800.);
    let near = drop_at(1200.);
    let cast = Command::Begin { caster: 0, id: 66 };
    *app.world_mut().get_mut::<GlobalTransform>(camera).unwrap() = GlobalTransform::from_translation(Vec3::X * 100.);
    app.world_mut().write_message(cast);
    app.update();
    assert_eq!(app.world().resource::<Party>().members[0].sp, 50);
    *app.world_mut().get_mut::<GlobalTransform>(camera).unwrap() = GlobalTransform::IDENTITY;
    use crate::mm6::game::map::collision::{BuildingColliders, CollisionWall};
    let center = Vec3::NEG_Z * 600.;
    let wall = CollisionWall::new(
        Vec3::Z,
        -600.,
        &[
            center - Vec3::X * 100.,
            center + Vec3::X * 100.,
            center + Vec3::Y * 100.,
        ],
    );
    app.insert_resource(BuildingColliders {
        walls: vec![wall],
        ..default()
    });
    app.world_mut().write_message(cast);
    app.update();
    assert_eq!(app.world().resource::<Party>().members[0].sp, 50);
    app.world_mut().remove_resource::<BuildingColliders>();
    app.world_mut().write_message(cast);
    app.update();
    let w = app.world();
    assert!(w.get::<DropItem>(near).is_none());
    assert!(w.get::<DropItem>(far).is_some());
    assert_eq!(w.resource::<Party>().members[0].sp, 20);
    assert_eq!(w.resource::<WorldState>().game_vars.item_count(120), 1);
    let found = w.resource::<ActiveSave>().party.characters[0]
        .inspect_item(openmm_data::save::inventory::equipment::Location::Pack(0))
        .unwrap();
    assert_eq!(found.id, 120);
    assert!(!found.identified());
    assert!(
        found
            .enchantment(w.resource::<GameAssets>().assets())
            .unwrap()
            .starts_with("+3 ")
    );
}

#[test]
#[ignore = "uses installed MM6 cure scrolls"]
fn weakness_reaction_targets_only_a_newly_affected_patient() {
    for (spell, condition) in [(53, 14), (55, 16), (64, 5)] {
        for mask in [0, 1 << condition, (1 << condition) | 2] {
            let mut app = learned_spell(12, 301, 2, 0);
            let w = app.world_mut();
            let mut save = w.remove_resource::<ActiveSave>().unwrap();
            let caster = &mut save.party.characters[0];
            assert!(caster.receive_item(w.resource::<GameAssets>().assets(), 199 + spell));
            let item = save
                .party
                .pick_up(0, openmm_data::save::inventory::equipment::Location::Pack(0))
                .unwrap();
            w.insert_resource(save);
            w.resource_mut::<Party>().members[2].conditions = mask;
            w.write_message(Command::Scroll {
                owner: 0,
                item,
                target: 2,
            });
            app.update();
            let speakers = app
                .world_mut()
                .resource_mut::<Messages<Reaction>>()
                .drain()
                .filter(|e| matches!(e.kind, Kind::Animation(25)))
                .map(|e| e.member)
                .collect::<Vec<_>>();
            assert_eq!(
                speakers,
                if mask == 1 << condition { vec![2] } else { vec![] },
                "spell {spell} mask {mask}"
            );
        }
    }
}

#[test]
#[ignore = "requires installed MM6"]
fn inspect_scroll_uses_no_mana_and_consumes_only_on_success() {
    let mut app = learned_spell(12, 301, 2, 0);
    let w = app.world_mut();
    let mut save = w.remove_resource::<ActiveSave>().unwrap();
    let c = &mut save.party.characters[0];
    assert!(c.receive_item(w.resource::<GameAssets>().assets(), 266));
    c.recovery_delay = 1;
    let item = save
        .party
        .pick_up(0, openmm_data::save::inventory::equipment::Location::Pack(0))
        .unwrap();
    w.insert_resource(save);
    w.resource_mut::<Party>().members[2].conditions = 2;
    let cmd = Command::Scroll {
        owner: 0,
        item,
        target: 2,
    };
    w.write_message(cmd);
    app.update();
    let w = app.world_mut();
    let party = &mut w.resource_mut::<ActiveSave>().party;
    assert_eq!(party.inspect_cursor(), Some(item));
    party.characters[0].recovery_delay = 0;
    w.write_message(cmd);
    app.update();
    assert_eq!(app.world().resource::<Party>().members[2].conditions, 0);
    assert_eq!(app.world().resource::<Party>().members[0].sp, 0);
    assert_eq!(app.world().resource::<ActiveSave>().party.cursor_item(), None);
}

#[test]
#[ignore = "installed MM6 Armageddon spellbook"]
fn armageddon_spends_mana_now_and_hits_after_two_unpaused_seconds() {
    use crate::mm6::{
        game::{
            actors::projectile::Flight,
            player::{Player, PlayerCamera},
            rendering::armageddon,
            sound::SoundManager,
            ui::UiMode,
        },
        screens::ui_assets::UiAssets,
    };
    let mut app = learned_spell(20, 397, 98, 300);
    app.init_resource::<UiAssets>()
        .add_systems(Update, armageddon::update.after(handle));
    let w = app.world_mut();
    w.spawn((Player, Transform::default()));
    w.spawn((Window::default(), bevy::window::PrimaryWindow));
    let camera = w
        .spawn((
            PlayerCamera,
            Camera3d::default(),
            Camera {
                viewport: Some(bevy::camera::Viewport {
                    physical_size: UVec2::new(468, 344),
                    ..default()
                }),
                ..default()
            },
        ))
        .id();
    let view = |app: &App| app.world().get::<Camera>(camera).unwrap().sub_camera_view;
    w.resource_mut::<Party>().members[0].hp = 200;
    w.resource_mut::<ActiveSave>().party.characters[0].hp = 200;
    w.write_message(Command::Begin { caster: 0, id: 98 });
    app.update();
    assert_eq!(app.world().resource::<Party>().members[0].sp, 150);
    let w = app.world_mut();
    assert_eq!(
        w.resource_mut::<Messages<PlayUiSoundEvent>>()
            .drain()
            .map(|s| s.sound_id)
            .collect::<Vec<_>>(),
        [18090]
    );
    let assets = w.resource::<GameAssets>();
    let mut sounds = SoundManager::from_game_assets(assets).unwrap();
    sounds.load_sound(18090, &mut Assets::default()).unwrap();
    let data = assets.data();
    assert!(!data.projectiles.get(4070).unwrap().frames(&data.dsft).is_empty());
    assert_eq!(w.query::<&Flight>().iter(w).filter(|f| !f.combat()).count(), 50);
    let tint = w
        .query_filtered::<Entity, With<armageddon::RedSky>>()
        .single(w)
        .unwrap();
    let quake = view(&app).unwrap();
    assert_eq!(quake.size, UVec2::new(468, 344));
    let hp = |app: &App| app.world().resource::<Party>().members[0].hp;
    assert_eq!(hp(&app), 200);
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(std::time::Duration::from_secs(1));
    app.world_mut().resource_mut::<UiState>().mode = UiMode::Building;
    app.update();
    assert_eq!(view(&app), Some(quake));
    app.world_mut().resource_mut::<UiState>().mode = UiMode::World;
    app.update();
    assert_eq!(hp(&app), 200);
    app.update();
    assert_eq!(view(&app), None);
    assert!(app.world().get_entity(tint).is_err());
    let after = hp(&app);
    assert!(after < 200);
    app.update();
    assert_eq!(hp(&app), after);
}

#[test]
#[ignore = "installed MM6 Create Food spellbook"]
fn noon_waiver_precedes_the_mana_check_and_keeps_recovery() {
    use crate::mm6::game::state::WorldState;
    let mut app = learned_spell(19, 377, 78, 0);
    app.init_resource::<WorldState>();
    app.world_mut().resource_mut::<WorldState>().game_vars.food = 0;
    for (when, expected) in [("11:59", 0), ("12:00", 1)] {
        let w = app.world_mut();
        assert!(w.resource_mut::<GameTime>().set_clock(when));
        w.write_message(Command::Begin { caster: 0, id: 78 });
        app.update();
        assert_eq!(app.world().resource::<WorldState>().game_vars.food, expected);
    }
    let party = &app.world().resource::<ActiveSave>().party;
    assert_eq!(party.food, 1);
    assert_eq!(party.characters[0].sp, 0);
    assert_eq!(party.characters[0].recovery_delay, 206);
}
