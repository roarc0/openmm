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
}

pub(crate) fn handle(
    mut commands: MessageReader<Command>,
    party: Res<Party>,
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
