//! Live attributes must agree across event checks, instructors and checkpoints.
use super::*;
use crate::mm6::game::events::houses::{HouseAction, handle};
use openmm_data::save::buffs::Personal;

#[test]
#[ignore = "installed New Sorpigal map, event table and campaign template"]
fn sword_might_counts_an_active_spell_but_not_an_expired_one() {
    let mut app = campaign();
    let now = app.world().resource::<GameTime>().total_minutes();
    app.world_mut().resource_mut::<Party>().active = 0;
    app.world_mut().resource_mut::<Party>().members[0].base_attrs[0] = 24;
    app.world_mut().resource_mut::<ActiveSave>().party.characters[0].grant_personal(Personal::Might, 1, 1, now + 1);
    reload(&mut app);
    app.world_mut().resource_mut::<GameTime>().advance_minutes(1);
    map_event(&mut app, 226);
    assert!(!app.world().resource::<WorldState>().game_vars.has_qbit(302));
    app.world_mut().resource_mut::<ActiveSave>().party.characters[0].grant_personal(Personal::Might, 1, 1, now + 10);
    reload(&mut app);
    map_event(&mut app, 226);
    assert!(app.world().resource::<WorldState>().game_vars.has_qbit(302));
    reload(&mut app);
    assert_eq!(app.world().resource::<Party>().members[0].base_attrs[0], 24);
    assert!(app.world().resource::<WorldState>().game_vars.has_qbit(302));
}

#[test]
#[ignore = "installed MM6 master instructor and checkpoint data"]
fn mace_master_rechecks_might_at_payment_and_saves_only_one_lesson() {
    let mut app = campaign();
    app.add_message::<HouseAction>()
        .add_systems(Update, handle.after(process_events));
    let now = app.world().resource::<GameTime>().total_minutes();
    let world = app.world_mut();
    let mut party = world.resource_mut::<Party>();
    party.active = 0;
    party.members[0].base_attrs[0] = 39;
    party.members[0].skills[6] = 0x48;
    world.resource_mut::<WorldState>().game_vars.gold = 6000;
    world.resource_mut::<ActiveSave>().party.characters[0].grant_personal(Personal::Might, 1, 1, now + 1);
    world.resource_mut::<UiState>().mode = UiMode::NpcDialogue;
    world.insert_resource(NpcProfile {
        id: 89,
        topics: vec![(213, "Mace".into())],
        ..default()
    });
    world.write_message(HouseAction::Offer(213));
    app.update();
    assert!(app.world().resource::<NpcProfile>().invitation.is_some());
    app.world_mut().resource_mut::<GameTime>().advance_minutes(1);
    app.world_mut().write_message(HouseAction::Accept);
    app.update();
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, 6000);
    assert_eq!(app.world().resource::<Party>().members[0].skills[6], 0x48);
    app.world_mut().resource_mut::<ActiveSave>().party.characters[0].grant_personal(Personal::Might, 1, 1, now + 10);
    for cmd in [HouseAction::Offer(213), HouseAction::Accept, HouseAction::Accept] {
        app.world_mut().write_message(cmd);
    }
    app.update();
    reload(&mut app);
    assert_eq!(app.world().resource::<WorldState>().game_vars.gold, 1000);
    assert_eq!(app.world().resource::<Party>().members[0].skills[6], 0x88);
}

#[test]
#[ignore = "installed MM6 class growth, event and save data"]
fn severe_disease_changes_vital_limits_before_and_after_a_checkpoint() {
    use openmm_data::{enums::EvtVariable as V, evt::GameEvent};
    let mut app = campaign();
    let m = &mut app.world_mut().resource_mut::<Party>().members[0];
    m.hp = 1;
    m.sp = 0;
    m.base_attrs[3] = 20;
    m.level = 10;
    app.world_mut().resource_mut::<Party>().active = 0;
    reload(&mut app);
    let hp = |app: &App| app.world().resource::<Party>().members[0].max_hp;
    let healthy = hp(&app);
    let fire = |app: &mut App, event| {
        app.world_mut().resource_mut::<EventQueue>().push_single(event);
        app.update();
    };
    fire(
        &mut app,
        GameEvent::Add {
            var: V::COND_DISEASED3,
            value: 1,
        },
    );
    let sick = hp(&app);
    assert!(sick < healthy, "expected {sick} < {healthy}");
    fire(
        &mut app,
        GameEvent::Add {
            var: V::HAS_FULL_HP,
            value: 0,
        },
    );
    assert_eq!(app.world().resource::<Party>().members[0].hp, sick);
    reload(&mut app);
    assert_eq!(hp(&app), sick);
    fire(
        &mut app,
        GameEvent::Subtract {
            var: V::COND_DISEASED3,
            value: 1,
        },
    );
    assert_eq!(hp(&app), healthy);
    assert_eq!(app.world().resource::<Party>().members[0].hp, sick);
    reload(&mut app);
    assert_eq!(hp(&app), healthy);
}
