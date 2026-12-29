//! Commit a completed inventory gesture only while its owner and item still match.
use super::reactions::{Cue, Kind, Reaction};
use crate::mm6::{
    assets::GameAssets,
    game::{
        actors::projectile,
        player::{PlayerCamera, party::Party},
        save::ActiveSave,
        sound::effects::Feedback,
        state::WorldState,
        ui::UiState,
    },
    screens::{FeedbackSound, runtime::ScreenActions},
};
use bevy::prelude::*;
use openmm_data::{
    assets::global_text::Label,
    save::inventory::{
        Stock,
        equipment::{Failure, InspectedItem, Location, Slot},
    },
};

#[derive(Message, Clone, Copy)]
pub(crate) struct Command {
    pub member: usize,
    pub from: Location,
    pub id: u16,
    pub destination: Destination,
}
#[derive(Clone, Copy)]
pub(crate) enum Destination {
    Use(Option<Slot>),
    Cell(usize),
    Give(usize),
    Stow,
    Examine,
    Portrait(usize),
    Mix(openmm_data::save::inventory::PackItem),
}

#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct InventoryFeedback<'w, 's> {
    commands: Commands<'w, 's>,
    camera: Query<'w, 's, &'static GlobalTransform, With<PlayerCamera>>,
    sounds: Feedback<'w>,
    effects: Option<MessageWriter<'w, super::reactions::PortraitEffect>>,
    screens: MessageWriter<'w, ScreenActions>,
}

impl InventoryFeedback<'_, '_> {
    fn explosion(&mut self) {
        use openmm_data::save::inventory::use_item::{BLAST_DISTANCE, BLAST_OBJECT};
        self.sounds.play(FeedbackSound::PotionExploded);
        self.screens.write(ScreenActions {
            actions: vec![r#"HideScreen("chdetails")"#.into()],
        });
        if let Ok(eye) = self.camera.single() {
            let center = eye.translation() + eye.forward() * BLAST_DISTANCE;
            projectile::flash(&mut self.commands, BLAST_OBJECT, center, 0.);
        }
    }
}

/// MM6.exe 0x41c556–0x41c764. One portrait reaction and voice per inspection.
pub(crate) fn appraisal_feedback(
    before: InspectedItem,
    after: InspectedItem,
    member: usize,
    assets: &GameAssets,
    reactions: &mut MessageWriter<Reaction>,
    ui: &mut UiState,
    now: f64,
) {
    let (animation, message) = if after.broken() {
        (11, Label::RepairFailed)
    } else if before.broken() {
        (10, Label::Repaired)
    } else if !after.identified() {
        (9, Label::IdentifyFailed)
    } else {
        let valuable = after.value(assets.assets()).is_some_and(|v| v >= 1000);
        (if valuable { 8 } else { 7 }, Label::Identified)
    };
    reactions.write(Reaction {
        member,
        kind: Kind::Animation(animation),
    });
    if let Some(text) = assets.data().text.get(message) {
        ui.footer.set_status(text, 2., now);
    }
}

pub(crate) fn handle(
    mut feedback: InventoryFeedback,
    mut commands: MessageReader<Command>,
    mut party: ResMut<Party>,
    clock: Res<crate::mm6::game::state::GameTime>,
    mut casting: MessageWriter<super::casting::Command>,
    mut save: ResMut<ActiveSave>,
    assets: Res<GameAssets>,
    mut world: ResMut<WorldState>,
    mut reactions: MessageWriter<Reaction>,
    mut ui: ResMut<UiState>,
    time: Res<Time>,
) {
    let data = assets.data();
    let Some(db) = data.items_table.as_ref() else {
        commands.clear();
        return;
    };
    for &Command {
        member,
        from,
        id,
        destination,
    } in commands.read()
    {
        if party.active != member {
            continue;
        }
        let c = &save.party.characters[member];
        let item = match from {
            Location::Pack(i) => {
                let Some(item) = c.pack_item(i).filter(|p| p.id == id) else {
                    continue;
                };
                Some(item)
            }
            Location::Worn(s) if c.equipped(s) == Some(id) => None,
            _ => continue,
        };
        let Some(info) = db.get(id) else { continue };
        let book = info.book_spell().is_some();
        let result = match destination {
            Destination::Examine => {
                if party.capable(member)
                    && let Some(before) = c.inspect_item(from)
                    && (!before.identified() || before.broken())
                {
                    let save = &mut *save;
                    if let Some(after) = save.party.examine(member, from, db, &save.npcs) {
                        if before.broken() && !after.broken() && matches!(from, Location::Worn(_)) {
                            party.members[member].refresh_maxima(
                                data.growth.as_ref(),
                                &save.party.characters[member],
                                clock.total_minutes(),
                            );
                        }
                        appraisal_feedback(
                            before,
                            after,
                            member,
                            &assets,
                            &mut reactions,
                            &mut ui,
                            time.elapsed_secs_f64(),
                        );
                    }
                }
                continue;
            }
            Destination::Mix(other) => {
                use openmm_data::save::inventory::use_item::{BLAST_REACTION, MIX_REACTION, Mix};
                let Some(held) = item else { continue };
                if !party.capable(member) {
                    continue;
                }
                let c = &mut save.party.characters[member];
                let Some(outcome) = c.mix(held, other, assets.assets()) else {
                    ui.footer
                        .set_status("Those items cannot be mixed", 2., time.elapsed_secs_f64());
                    continue;
                };
                world.game_vars.remove_item(id.into(), 1);
                world.game_vars.remove_item(other.id.into(), 1);
                match outcome {
                    Mix::Made(result) => {
                        reactions.write(Reaction {
                            member,
                            kind: Kind::Animation(MIX_REACTION),
                        });
                        world.game_vars.give_item(result.into(), 1);
                        if id > 163 && other.id > 163 {
                            world.game_vars.give_item(163, 1);
                        }
                        world.game_vars.add_autonote(i32::from(result) - 110);
                        if let Some(product) = db.get(result) {
                            ui.footer.set_status(&product.name, 2., time.elapsed_secs_f64());
                        }
                    }
                    Mix::Explosion(tier) => {
                        let m = &mut party.members[member];
                        let mut rng = crate::mm6::game::player::party::creation::SplitMix64::seeded();
                        c.hp = m.hp.into();
                        c.sp = m.sp.into();
                        use openmm_data::save::inventory::use_item::BlastOutcome;
                        let save = &mut *save;
                        let outcome = save.party.blast(
                            &save.npcs,
                            member,
                            tier,
                            &mut m.conditions,
                            clock.total_minutes(),
                            data.growth.as_ref(),
                            || rng.next_u64(),
                        );
                        let c = &save.party.characters[member];
                        m.hp = c.hp as i16;
                        m.sp = c.sp as i16;
                        let message = match outcome {
                            BlastOutcome::Eradicated => format!("{} was eradicated!", m.name),
                            BlastOutcome::Fire(lost) => {
                                if lost > 0 {
                                    reactions.write(Reaction {
                                        member,
                                        kind: Kind::Animation(openmm_data::assets::monsters::combat::DAMAGED),
                                    });
                                }
                                format!("The mixture exploded! {} lost {lost} HP.", m.name)
                            }
                        };
                        m.refresh_maxima(
                            data.growth.as_ref(),
                            &save.party.characters[member],
                            clock.total_minutes(),
                        );
                        feedback.explosion();
                        reactions.write(Reaction {
                            member,
                            kind: Kind::Animation(BLAST_REACTION),
                        });
                        ui.footer.set_status(&message, 2., time.elapsed_secs_f64());
                    }
                }
                continue;
            }
            Destination::Portrait(to) if to < 4 => {
                let Some(held) = item else { continue };
                if held.broken() {
                    Err(Failure::Broken)
                } else if let Some(sound) = openmm_data::save::inventory::use_item::instrument_sound(id) {
                    feedback.sounds.play_id(Some(sound));
                    reactions.write(Reaction::animation(to, 93));
                    Ok(())
                } else if id == 447 {
                    let m = &mut party.members[to];
                    if !save.party.draw_fate(
                        member,
                        held,
                        to,
                        clock.total_minutes(),
                        clock.ticks(),
                        &mut m.conditions,
                    ) {
                        continue;
                    }
                    let c = &save.party.characters[to];
                    m.base_attrs = c.base_stats;
                    m.resistances = c.resistances;
                    m.refresh_maxima(data.growth.as_ref(), c, clock.total_minutes());
                    world.game_vars.remove_item(id.into(), 1);
                    feedback.sounds.play_id(Some(219));
                    reactions.write(Reaction {
                        member: to,
                        kind: Kind::Animation(93),
                    });
                    Ok(())
                } else if id == openmm_data::save::inventory::use_item::MAGIC_HORSESHOE {
                    use crate::mm6::game::optional::OptionalWrite;
                    let Some(points) = save
                        .party
                        .use_horseshoe(member, held, to, party.members[to].skill_points)
                    else {
                        continue;
                    };
                    party.members[to].skill_points = points;
                    world.game_vars.remove_item(id.into(), 1);
                    feedback.sounds.play(FeedbackSound::HorseshoeUsed);
                    feedback.effects.try_write(super::reactions::PortraitEffect {
                        member: to,
                        sparkle: openmm_data::assets::portraits::Sparkle::Vital,
                    });
                    reactions.write(Reaction {
                        member: to,
                        kind: Kind::Animation(93),
                    });
                    Ok(())
                } else if (200..=298).contains(&id) {
                    casting.write(super::casting::Command::Scroll {
                        owner: member,
                        item: held,
                        target: to,
                    });
                    continue;
                } else if book && party.capable(to) {
                    save.party.characters[to]
                        .learn_from_book(held, db)
                        .inspect_err(|reason| {
                            if matches!(reason, Failure::Skill) {
                                reactions.write(Reaction::house(to, Cue::CannotLearn));
                            }
                        })
                        .map(|_| {
                            save.party.characters[member].consume_pack(held);
                            world.game_vars.remove_item(id.into(), 1);
                            reactions.write(Reaction::house(to, Cue::Learned));
                        })
                } else if (160..=188).contains(&id) {
                    let m = &mut party.members[to];
                    let c = &mut save.party.characters[to];
                    c.hp = m.hp.into();
                    c.sp = m.sp.into();
                    if !c.drink(
                        id,
                        &mut m.conditions,
                        m.max_hp,
                        m.max_sp,
                        clock.ticks(),
                        ui.mode == crate::mm6::game::ui::UiMode::TurnBattle,
                    ) {
                        ui.footer.set_status("No effect", 2., time.elapsed_secs_f64());
                        continue;
                    }
                    m.hp = c.hp as i16;
                    m.sp = c.sp as i16;
                    m.base_attrs = c.base_stats;
                    m.attr_bonuses = c.stat_bonuses;
                    m.resistance_bonuses = c.resistance_bonuses;
                    if matches!(id, 166 | 172 | 178 | 181..=188) {
                        m.refresh_maxima(data.growth.as_ref(), c, clock.total_minutes());
                    }
                    save.party.characters[member].consume_pack(held);
                    world.game_vars.remove_item(id.into(), 1);
                    if id >= 164 {
                        world.game_vars.give_item(163, 1);
                    }
                    // VI 0x45908C–0x4596DE. The poisonous reagent skips the drink expression.
                    if id != 160 {
                        reactions.write(Reaction {
                            member: to,
                            kind: Kind::Animation(36),
                        });
                    }
                    feedback.sounds.play_id(Some(if id >= 164 { 210 } else { 211 }));
                    Ok(())
                } else {
                    Err(Failure::Invalid)
                }
            }
            Destination::Use(preferred) => {
                let Some(item) = item else { continue };
                if !party.capable(member) {
                    continue;
                }
                let c = &mut save.party.characters[member];
                if book {
                    let result = c.read_book(item, db);
                    match result {
                        Ok(_) => {
                            world.game_vars.remove_item(id.into(), 1);
                            reactions.write(Reaction::house(member, Cue::Learned));
                        }
                        Err(Failure::Skill) => {
                            reactions.write(Reaction::house(member, Cue::CannotLearn));
                        }
                        _ => {}
                    }
                    result.map(|_| ())
                } else {
                    c.change_gear(item, db, preferred, |old| {
                        let pic = assets.lod().item_icon(&old.pic_file)?;
                        Some(Stock::footprint(pic.width(), pic.height()))
                    })
                    .map(|_| ())
                }
            }
            _ => {
                let Some(image) = assets.lod().item_icon(&info.pic_file) else {
                    continue;
                };
                let size = Stock::footprint(image.width(), image.height());
                let chars = &mut save.party.characters;
                let moved = match destination {
                    Destination::Cell(i) => chars[member].place(from, i, size),
                    Destination::Stow => (0..openmm_data::save::character::SaveCharacter::PACK_CELLS)
                        .any(|i| chars[member].place(from, i, size)),
                    Destination::Give(to) => {
                        let Some(item) = item else { continue };
                        let Ok([src, dst]) = chars.get_disjoint_mut([member, to]) else {
                            continue;
                        };
                        src.give(item, dst, size)
                    }
                    _ => false,
                };
                moved.then_some(()).ok_or(Failure::Occupied)
            }
        };
        let text = |key| data.text.get(key).unwrap_or_default();
        let msg = match result {
            Ok(()) => {
                if matches!(from, Location::Worn(_)) || matches!(destination, Destination::Use(_)) && !book {
                    party.members[member].refresh_maxima(
                        data.growth.as_ref(),
                        &save.party.characters[member],
                        clock.total_minutes(),
                    );
                }
                ui.footer.dismiss_status();
                continue;
            }
            Err(Failure::Known) => text(Label::AlreadyKnown).replace("%s", &info.name),
            Err(Failure::Skill) if book => text(Label::NeedSchool).replace("%s", &info.name),
            Err(Failure::Skill) => {
                // VI 0x45A0CC, distinct from a failed spellbook lesson.
                reactions.write(Reaction::animation(member, 39));
                text(Label::NeedSkill).replace("%s", &party.members[member].name)
            }
            Err(Failure::Broken) => text(Label::Broken).into(),
            Err(Failure::Occupied) => text(Label::Full).into(),
            Err(Failure::Invalid) => continue,
        };
        ui.footer.set_status(&msg, 2., time.elapsed_secs_f64());
    }
}

#[cfg(test)]
fn inventory_app(items: &[u16]) -> App {
    use crate::mm6::game::sound::effects::{PlayUiSoundEvent, test_hud};
    use openmm_data::save::character::{CHARACTER_SIZE, SaveCharacter};
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::from_file(crate::mm6::game::save::slots::new_game_template()).unwrap();
    let c = &mut save.party.characters[0];
    *c = SaveCharacter::parse(&[0; CHARACTER_SIZE]);
    for &id in items {
        assert!(c.receive_item(assets.assets(), id));
    }
    let mut app = App::new();
    app.insert_resource(save)
        .insert_resource(assets)
        .init_resource::<Party>()
        .insert_resource(test_hud())
        .init_resource::<crate::mm6::game::state::GameTime>()
        .init_resource::<WorldState>()
        .init_resource::<UiState>()
        .init_resource::<Time>()
        .add_message::<Command>()
        .add_message::<super::casting::Command>()
        .add_message::<Reaction>()
        .add_message::<PlayUiSoundEvent>()
        .add_message::<ScreenActions>()
        .add_systems(Update, handle);
    app
}

#[test]
#[ignore = "installed MM6 inventory and spells"]
fn inspect_potion_heals_recipient_and_returns_bottle_to_owner() {
    let mut app = inventory_app(&[164]);
    let mut party = app.world_mut().resource_mut::<Party>();
    party.members[2].hp = 4;
    party.members[2].max_hp = 20;
    let command = Command {
        member: 0,
        from: Location::Pack(0),
        id: 164,
        destination: Destination::Portrait(2),
    };
    for expected in [1, 0] {
        app.world_mut().write_message(command);
        app.update();
        assert_eq!(app.world().resource::<Party>().members[2].hp, 14);
        let saved = &app.world().resource::<ActiveSave>().party;
        assert_eq!(saved.characters[2].hp, 14);
        assert_eq!(saved.characters[0].pack_item(0).unwrap().id, 163);
        let w = app.world_mut();
        let events = w.resource_mut::<Messages<Reaction>>().drain().collect::<Vec<_>>();
        assert_eq!(events.len(), expected);
        assert!(
            events
                .iter()
                .all(|e| e.member == 2 && matches!(e.kind, Kind::Animation(36)))
        );
        let sounds = w
            .resource_mut::<Messages<crate::mm6::game::sound::effects::PlayUiSoundEvent>>()
            .drain()
            .map(|e| e.sound_id)
            .collect::<Vec<_>>();
        assert_eq!(sounds, vec![210; expected]);
    }
}

#[test]
#[ignore = "installed MM6 inventory and spells"]
fn recipient_reacts_to_an_unlearnable_book_without_consuming_it() {
    let mut app = inventory_app(&[301]);
    let w = app.world_mut();
    w.resource_mut::<Party>().members[2].hp = 10;
    w.resource_mut::<ActiveSave>().party.characters[2] =
        openmm_data::save::character::SaveCharacter::parse(&[0; openmm_data::save::character::CHARACTER_SIZE]);
    w.write_message(Command {
        member: 0,
        from: Location::Pack(0),
        id: 301,
        destination: Destination::Portrait(2),
    });
    app.update();
    let w = app.world_mut();
    assert_eq!(
        w.resource::<ActiveSave>().party.characters[0].pack_item(0).unwrap().id,
        301
    );
    let events = w.resource_mut::<Messages<Reaction>>().drain().collect::<Vec<_>>();
    assert!(matches!(
        events.as_slice(),
        [Reaction {
            member: 2,
            kind: Kind::Animation(20)
        }]
    ));
}

#[cfg(test)]
fn mix_red_with(target: u16) -> App {
    use openmm_data::save::character::SaveCharacter;
    let mut app = inventory_app(&[164, target]);
    let world = app.world_mut();
    let c = &world.resource::<ActiveSave>().party.characters[0];
    let other = (0..SaveCharacter::PACK_CELLS)
        .filter_map(|cell| c.pack_item(cell))
        .find(|p| p.id == target)
        .unwrap();
    world.resource_mut::<Party>().members[0].hp = 1;
    world.spawn((PlayerCamera, GlobalTransform::IDENTITY));
    for _ in 0..2 {
        world.write_message(Command {
            member: 0,
            from: Location::Pack(0),
            id: 164,
            destination: Destination::Mix(other),
        });
    }
    app.update();
    app
}

#[test]
#[ignore = "installed MM6 recipes"]
fn successful_potion_mix_keeps_inventory_open_without_a_blast() {
    let app = mix_red_with(165);
    let w = app.world();
    assert_eq!(w.resource::<Party>().members[0].hp, 1);
    assert!(w.resource::<Messages<ScreenActions>>().is_empty());
    assert!(
        w.resource::<Messages<crate::mm6::game::sound::effects::PlayUiSoundEvent>>()
            .is_empty()
    );
    let mut reactions = w.resource::<Messages<Reaction>>().iter_current_update_messages();
    assert!(matches!(reactions.next().unwrap().kind, Kind::Animation(16)));
    assert!(reactions.next().is_none());
}

#[test]
#[ignore = "installed MM6 recipes, portraits, sprites and Audio.snd"]
fn potion_blast_commits_once_with_sound_reaction_and_impact() {
    use crate::mm6::game::sound::{SoundManager, effects::PlayUiSoundEvent};
    use bevy::audio::Decodable;
    let mut app = mix_red_with(168);
    let w = app.world_mut();
    let mixer = &w.resource::<Party>().members[0];
    assert!((-19..=-9).contains(&mixer.hp));
    assert_ne!(mixer.conditions & (1 << 14), 0);
    let saved = &w.resource::<ActiveSave>().party.characters[0];
    assert_eq!(saved.hp, i32::from(mixer.hp));
    assert_eq!(saved.item_ids().count(), 0);
    let sounds: Vec<_> = w
        .resource::<Messages<PlayUiSoundEvent>>()
        .iter_current_update_messages()
        .map(|s| s.sound_id)
        .collect();
    assert_eq!(sounds, [8]);
    let assets = w.resource::<GameAssets>();
    let data = assets.data();
    use openmm_data::save::inventory::use_item::{BLAST_OBJECT, BLAST_REACTION, MIX_REACTION};
    assert_eq!(data.interface.reaction(MIX_REACTION, 0), (Some(22), Some(38)));
    assert_eq!(data.interface.reaction(BLAST_REACTION, 0), (Some(12), Some(41)));
    assert_eq!(BLAST_OBJECT, 1051);
    let impact = data.projectiles.get(BLAST_OBJECT).unwrap();
    assert!(impact.seconds() > 0. && !impact.frames(&data.dsft).is_empty());
    let mut manager = SoundManager::from_game_assets(assets).unwrap();
    let mut audio = Assets::<AudioSource>::default();
    let clip = manager.load_sound(sounds[0], &mut audio).unwrap();
    assert!(audio.get(&clip).unwrap().decoder().any(|s| s.abs() > 0.001));
    let animations: Vec<_> = w
        .resource::<Messages<Reaction>>()
        .iter_current_update_messages()
        .filter_map(|r| match r.kind {
            super::reactions::Kind::Animation(id) => Some((r.member, id)),
            _ => None,
        })
        .collect();
    assert_eq!(animations, [(0, 24), (0, 17)]);
    let actions = w
        .resource::<Messages<ScreenActions>>()
        .iter_current_update_messages()
        .next()
        .unwrap();
    assert_eq!(actions.actions, [r#"HideScreen("chdetails")"#]);
    assert_eq!(
        w.query::<&Transform>()
            .iter(w)
            .filter(|tf| tf.translation == Vec3::NEG_Z * 64.)
            .count(),
        1
    );
}

#[test]
#[ignore = "installed MM6 artifacts and class growth"]
fn equipping_and_stowing_arthur_refreshes_maximum_health_without_healing() {
    let mut app = inventory_app(&[409]);
    let c = &mut app.world_mut().resource_mut::<ActiveSave>().party.characters[0];
    c.birth_year = 1140;
    c.level = 1;
    c.base_stats.fill(13);
    let mut party = app.world_mut().resource_mut::<Party>();
    party.members[0].hp = 15;
    party.members[0].max_hp = 34;
    app.world_mut().write_message(Command {
        member: 0,
        from: Location::Pack(0),
        id: 409,
        destination: Destination::Use(None),
    });
    app.update();
    let m = &app.world().resource::<Party>().members[0];
    assert!(m.max_hp > 34);
    assert_eq!(m.hp, 15);
    app.world_mut().write_message(Command {
        member: 0,
        from: Location::Worn(Slot::Helm),
        id: 409,
        destination: Destination::Stow,
    });
    app.update();
    let m = &app.world().resource::<Party>().members[0];
    assert_eq!((m.hp, m.max_hp), (15, 34));
}

#[test]
#[ignore = "uses the installed Magic Horseshoe and DSOUNDS"]
fn horseshoe_awards_the_right_clicked_character_once() {
    check_horseshoe_award(2);
}

#[test]
#[ignore = "uses the installed Magic Horseshoe and DSOUNDS"]
fn horseshoe_awards_its_owner_once() {
    check_horseshoe_award(0);
}

#[cfg(test)]
fn check_horseshoe_award(recipient: usize) {
    use crate::mm6::game::{events::reactions::PortraitEffect, sound::effects::PlayUiSoundEvent};
    let mut app = inventory_app(&[463]);
    app.add_message::<PortraitEffect>();
    let before = app.world().resource::<Party>().members[recipient].skill_points;
    for _ in 0..2 {
        app.world_mut().write_message(Command {
            member: 0,
            from: Location::Pack(0),
            id: 463,
            destination: Destination::Portrait(recipient),
        });
        app.update();
    }
    let w = app.world_mut();
    let characters = &w.resource::<ActiveSave>().party.characters;
    assert!(characters[0].pack_item(0).is_none());
    assert_eq!(characters[recipient].skill_points, before + 2);
    assert_eq!(w.resource::<Party>().members[recipient].skill_points, before + 2);
    assert_eq!(
        w.resource_mut::<Messages<PlayUiSoundEvent>>()
            .drain()
            .map(|e| e.sound_id)
            .collect::<Vec<_>>(),
        [217]
    );
    assert_eq!(
        w.resource_mut::<Messages<PortraitEffect>>()
            .drain()
            .map(|e| e.member)
            .collect::<Vec<_>>(),
        [recipient]
    );
}

#[test]
#[ignore = "installed VI weapon table"]
fn equipment_refusal_reacts_without_consuming_the_weapon() {
    let mut app = inventory_app(&[42]);
    let w = app.world_mut();
    w.resource_mut::<Party>().members[0].hp = 10;
    w.write_message(Command {
        member: 0,
        from: Location::Pack(0),
        id: 42,
        destination: Destination::Use(None),
    });
    app.update();
    let w = app.world_mut();
    assert_eq!(
        w.resource::<ActiveSave>().party.characters[0].pack_item(0).unwrap().id,
        42
    );
    let events = w.resource_mut::<Messages<Reaction>>().drain().collect::<Vec<_>>();
    assert!(matches!(
        events.as_slice(),
        [Reaction {
            member: 0,
            kind: Kind::Animation(39)
        }]
    ));
}

#[test]
#[ignore = "installed VI instrument items and sounds"]
fn instrument_reacts_on_the_recipient_and_stays_in_the_pack() {
    use crate::mm6::game::sound::effects::PlayUiSoundEvent;
    for (id, sound) in [(461, 218), (462, 215), (475, 219), (478, 216), (479, 217)] {
        let mut app = inventory_app(&[id]);
        app.world_mut().write_message(Command {
            member: 0,
            from: Location::Pack(0),
            id,
            destination: Destination::Portrait(3),
        });
        app.update();
        let w = app.world_mut();
        let events = w.resource_mut::<Messages<Reaction>>().drain().collect::<Vec<_>>();
        assert!(matches!(
            events.as_slice(),
            [Reaction {
                member: 3,
                kind: Kind::Animation(93)
            }]
        ));
        let sounds = w
            .resource_mut::<Messages<PlayUiSoundEvent>>()
            .drain()
            .map(|e| e.sound_id)
            .collect::<Vec<_>>();
        assert_eq!(sounds, [sound]);
        assert_eq!(
            w.resource::<ActiveSave>().party.characters[0].pack_item(0).unwrap().id,
            id
        );
    }
}
