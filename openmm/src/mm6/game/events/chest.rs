//! EVT opens the native map record. A click revalidates the active chest
//! and item before changing either the chest or a character's backpack.
pub(crate) mod blast;
use super::reactions::{Cue, Kind, Reaction};
use crate::mm6::{
    assets::GameAssets,
    game::{
        actors::damage::wound,
        optional::OptionalWrite,
        player::party::{Party, creation::SplitMix64},
        save::ActiveSave,
        sound::effects::{Feedback, PlayUiSoundEvent},
        state::WorldState,
        ui::{UiMode, UiState},
    },
    screens::{FeedbackSound, runtime::ScreenLayers},
};
use bevy::prelude::*;
use openmm_data::{
    assets::global_text::Label,
    save::{
        character::SaveCharacter,
        inventory::{chest::Loot, equipment::disarm},
    },
    utils::MapName,
};

#[derive(Resource)]
pub(crate) struct Open {
    pub map: MapName,
    pub id: u8,
}
#[derive(Message)]
pub(crate) struct Take {
    pub chest: u8,
    pub cell: usize,
    pub item: u16,
}

pub(crate) fn toggle(id: i32, flag: i32, on: u8, map: &MapName, save: &mut ActiveSave, assets: &GameAssets) {
    if let Ok(id) = u8::try_from(id)
        && let Ok(mask) = u16::try_from(flag)
        && let Some((chest, _)) = save.chest(assets.assets(), map, id)
    {
        if on != 0 {
            chest.flags |= mask;
        } else {
            chest.flags &= !mask;
        }
    }
}

pub(crate) fn open(
    id: u8,
    map: &MapName,
    save: &mut ActiveSave,
    party: &mut Party,
    assets: &GameAssets,
    (eye, source): (Vec3, Vec3),
    rng: &mut SplitMix64,
    reactions: &mut MessageWriter<Reaction>,
    sounds: &mut Option<MessageWriter<PlayUiSoundEvent>>,
    commands: &mut Commands,
) -> bool {
    let data = assets.data();
    let score = save.party.disarm_score(party.active, &save.npcs);
    let Some((chest, _)) = save.chest(assets.assets(), map, id) else {
        return false;
    };
    if chest.flags & 1 != 0
        && let Some(stats) = data.mapstats.get(&map.filename())
    {
        chest.flags &= !1;
        if !disarm::passes(score, stats.lock, rng.next_u64()) {
            save.trigger_trap(blast::Blast::new(eye, source, stats.trap_d20_count, rng), party.active);
            sounds.try_write(PlayUiSoundEvent { sound_id: 8 });
            return false;
        }
        reactions.write(Reaction {
            member: party.active,
            kind: Kind::Animation(4),
        });
    }
    sounds.try_write(PlayUiSoundEvent { sound_id: 208 });
    commands.insert_resource(Open { map: map.clone(), id });
    true
}

pub(crate) fn handle(
    mut requests: MessageReader<Take>,
    mut open: Option<ResMut<Open>>,
    mut save: ResMut<ActiveSave>,
    party: Res<Party>,
    assets: Res<GameAssets>,
    layers: Res<ScreenLayers>,
    mut world: ResMut<WorldState>,
    mut ui: ResMut<UiState>,
    mut reactions: MessageWriter<Reaction>,
    mut sounds: Feedback,
    time: Res<Time>,
) {
    for req in requests.read() {
        let Some(open) = open.as_mut() else { continue };
        if ui.mode != UiMode::Chest
            || layers.top_modal_id() != Some("chest")
            || open.map != world.map.name
            || open.id != req.chest
        {
            continue;
        }
        let Some((chest, members)) = save.chest(assets.assets(), &open.map, open.id) else {
            continue;
        };
        let Some(item) = chest.inspect(req.cell).filter(|item| item.id == req.item) else {
            continue;
        };
        let data = assets.data();
        let text = |key| data.text.get(key).unwrap_or_default();
        let message = match chest.take(assets.assets(), req.cell, &mut members.characters[party.active]) {
            Some(Loot::Gold(raw)) => {
                let (total, fee) = data
                    .prof_table
                    .as_ref()
                    .map_or((raw, 0), |db| members.found_gold(raw, db));
                let vars = &mut world.game_vars;
                vars.gold = vars.gold.saturating_add(total - fee);
                members.gold = vars.gold;
                sounds.play(FeedbackSound::GoldChanged);
                text(if fee > 0 {
                    Label::FoundGoldShared
                } else {
                    Label::FoundGold
                })
                .replacen("%lu", &total.to_string(), 1)
                .replacen("%lu", &fee.to_string(), 1)
            }
            Some(Loot::Item(id)) => {
                world.game_vars.give_item(i32::from(id), 1);
                sounds.play(FeedbackSound::ItemPickedUp);
                let name = data
                    .items_table
                    .as_ref()
                    .and_then(|db| db.get(id))
                    .map_or("", |i| i.display_name(item.identified()));
                text(Label::FoundItem).replacen("%s", name, 1)
            }
            None => {
                reactions.write(Reaction::house(party.active, Cue::CantCarry));
                text(Label::PackFull).to_owned()
            }
        };
        open.set_changed();
        ui.footer.set_status(&message, 2., time.elapsed_secs_f64());
    }
}

#[test]
#[ignore = "uses the installed D01 trap and chest inventory"]
fn failed_disarm_then_reopen_and_pick_up_once() {
    fn attempt(
        mut commands: Commands,
        current: Option<Res<Open>>,
        mut save: ResMut<ActiveSave>,
        world: Res<WorldState>,
        assets: Res<GameAssets>,
        mut party: ResMut<Party>,
        mut reactions: MessageWriter<Reaction>,
        mut sounds: Option<MessageWriter<PlayUiSoundEvent>>,
    ) {
        if current.is_none() {
            open(
                1,
                &world.map.name,
                &mut save,
                &mut party,
                &assets,
                (Vec3::ZERO, Vec3::Z * 128.),
                &mut SplitMix64::seeded(),
                &mut reactions,
                &mut sounds,
                &mut commands,
            );
        }
    }

    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    let map = MapName::try_from("d01.blv").unwrap();
    let mut runtime = WorldState::default();
    runtime.map.name = map.clone();
    let mut party = Party::default();
    for m in &mut party.members {
        m.hp = 500;
        m.conditions = 0;
    }
    party.active = 1;
    save.party.characters[1].skills[29] = 0;
    toggle(1, 1, 0, &map, &mut save, &assets);
    assert_eq!(save.loaded_chest(&map, 1).unwrap().flags & 1, 0);
    toggle(1, 1, 1, &map, &mut save, &assets);
    let mut app = App::new();
    app.insert_resource(save)
        .insert_resource(assets)
        .insert_resource(runtime)
        .insert_resource(party)
        .init_resource::<Time>()
        .init_resource::<ScreenLayers>()
        .init_resource::<UiState>()
        .add_message::<Take>()
        .add_message::<Reaction>()
        .add_message::<PlayUiSoundEvent>()
        .add_systems(Update, (attempt, handle).chain());
    app.update();
    assert!(!app.world().contains_resource::<Open>());
    let save = app.world().resource::<ActiveSave>();
    let chest = save.loaded_chest(&map, 1).unwrap();
    assert_eq!(chest.flags & 1, 0);
    let (cell, item) = chest.items().find(|&(_, id)| id == 543).unwrap();
    app.update();
    let world = app.world_mut();
    assert_eq!(world.resource::<Open>().id, 1);
    world.resource_mut::<UiState>().mode = UiMode::Chest;
    let screen: crate::mm6::screens::Screen =
        ron::from_str(include_str!("../../../../assets/mm6/screens/chest.ron")).unwrap();
    let mut layers = world.resource_mut::<ScreenLayers>();
    layers.screens.insert("chest".into(), screen);
    layers.order.push("chest".into());
    world.resource_mut::<Messages<Reaction>>().clear();
    let mut full = world.resource::<ActiveSave>().party.characters[1].clone();
    while full.receive_item(world.resource::<GameAssets>().assets(), item) {}
    let original = std::mem::replace(&mut world.resource_mut::<ActiveSave>().party.characters[1], full);
    world.write_message(Take { chest: 1, cell, item });
    app.update();
    let world = app.world_mut();
    let events = world.resource_mut::<Messages<Reaction>>().drain().collect::<Vec<_>>();
    assert!(matches!(
        events.as_slice(),
        [Reaction {
            member: 1,
            kind: Kind::Animation(15)
        }]
    ));
    world.resource_mut::<ActiveSave>().party.characters[1] = original;
    for _ in 0..2 {
        world.write_message(Take { chest: 1, cell, item });
    }
    app.update();
    let save = app.world().resource::<ActiveSave>();
    assert_eq!(
        app.world()
            .resource::<WorldState>()
            .game_vars
            .item_count(i32::from(item)),
        1
    );
    assert!(save.party.characters[1].item_ids().any(|id| id == item));
    assert!(
        !save
            .loaded_chest(&map, 1)
            .unwrap()
            .items()
            .any(|pair| pair == (cell, item))
    );
}
