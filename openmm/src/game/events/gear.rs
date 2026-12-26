//! Commit a completed inventory gesture only while its owner and item still match.
use super::reactions::{Cue, Reaction};
use crate::{
    assets::GameAssets,
    game::{player::party::Party, save::ActiveSave, state::WorldState, ui::UiState},
};
use bevy::prelude::*;
use openmm_data::{
    assets::global_text::Label,
    save::inventory::{
        Stock,
        equipment::{Failure, Location, Slot},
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

pub(crate) fn handle(
    mut commands: MessageReader<Command>,
    mut party: ResMut<Party>,
    clock: Res<crate::game::state::GameTime>,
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
                if party.capable(member) {
                    let before = c.inspect_item(from);
                    let save = &mut *save;
                    if let Some(after) = save.party.examine(member, from, db, &save.npcs) {
                        let message = if !after.identified() {
                            "Identify skill too low"
                        } else if after.broken() {
                            "Repair skill too low"
                        } else if before.is_some_and(|b| b.broken()) {
                            "Item repaired"
                        } else {
                            "Item identified"
                        };
                        ui.footer.set_status(message, 2., time.elapsed_secs_f64());
                    }
                }
                continue;
            }
            Destination::Mix(other) => {
                use openmm_data::save::inventory::use_item::Mix;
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
                        let mut rng = crate::game::player::party::creation::SplitMix64::seeded();
                        c.hp = m.hp.into();
                        c.sp = m.sp.into();
                        save.party.blast(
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
                        ui.footer
                            .set_status("The mixture exploded!", 2., time.elapsed_secs_f64());
                    }
                }
                continue;
            }
            Destination::Portrait(to) if to < 4 => {
                let Some(held) = item else { continue };
                if held.broken() {
                    Err(Failure::Broken)
                } else if (200..=298).contains(&id) {
                    casting.write(super::casting::Command::Scroll {
                        owner: member,
                        item: held,
                        target: to,
                    });
                    continue;
                } else if book && party.capable(to) {
                    save.party.characters[to].learn_from_book(held, db).map(|_| {
                        save.party.characters[member].consume_pack(held);
                        world.game_vars.remove_item(id.into(), 1);
                        reactions.write(Reaction::house(to, Cue::Learned));
                    })
                } else if (160..=188).contains(&id) {
                    let m = &mut party.members[to];
                    let c = &mut save.party.characters[to];
                    c.hp = m.hp.into();
                    c.sp = m.sp.into();
                    if !c.drink(id, &mut m.conditions, m.max_hp, m.max_sp, clock.total_minutes()) {
                        ui.footer.set_status("No effect", 2., time.elapsed_secs_f64());
                        continue;
                    }
                    m.hp = c.hp as i16;
                    m.sp = c.sp as i16;
                    m.base_attrs = c.base_stats;
                    m.attr_bonuses = c.stat_bonuses;
                    m.resistance_bonuses = c.resistance_bonuses;
                    if matches!(id, 166 | 172 | 178 | 181..=188) {
                        m.refresh_maxima(data.growth.as_ref(), &c.empowered(clock.total_minutes()));
                    }
                    save.party.characters[member].consume_pack(held);
                    world.game_vars.remove_item(id.into(), 1);
                    if id >= 164 {
                        world.game_vars.give_item(163, 1);
                    }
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
                ui.footer.dismiss_status();
                continue;
            }
            Err(Failure::Known) => text(Label::AlreadyKnown).replace("%s", &info.name),
            Err(Failure::Skill) if book => text(Label::NeedSchool).replace("%s", &info.name),
            Err(Failure::Skill) => text(Label::NeedSkill).replace("%s", &party.members[member].name),
            Err(Failure::Broken) => text(Label::Broken).into(),
            Err(Failure::Occupied) => text(Label::Full).into(),
            Err(Failure::Invalid) => continue,
        };
        ui.footer.set_status(&msg, 2., time.elapsed_secs_f64());
    }
}

#[test]
#[ignore = "installed MM6 inventory and spells"]
fn inspect_potion_heals_recipient_and_returns_bottle_to_owner() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::from_file(crate::game::save::slots::new_game_template()).unwrap();
    let c = &mut save.party.characters[0];
    *c = openmm_data::save::character::SaveCharacter::parse(&[0; openmm_data::save::character::CHARACTER_SIZE]);
    assert!(c.receive_item(assets.assets(), 164));
    let mut party = Party::default();
    party.members[2].hp = 4;
    party.members[2].max_hp = 20;
    let mut app = App::new();
    app.insert_resource(save)
        .insert_resource(assets)
        .insert_resource(party)
        .init_resource::<crate::game::state::GameTime>()
        .init_resource::<WorldState>()
        .init_resource::<UiState>()
        .init_resource::<Time>()
        .add_message::<Command>()
        .add_message::<super::casting::Command>()
        .add_message::<Reaction>()
        .add_systems(Update, handle);
    let command = Command {
        member: 0,
        from: Location::Pack(0),
        id: 164,
        destination: Destination::Portrait(2),
    };
    for _ in 0..2 {
        app.world_mut().write_message(command);
        app.update();
        assert_eq!(app.world().resource::<Party>().members[2].hp, 14);
        let saved = &app.world().resource::<ActiveSave>().party;
        assert_eq!(saved.characters[2].hp, 14);
        assert_eq!(saved.characters[0].pack_item(0).unwrap().id, 163);
    }
}
