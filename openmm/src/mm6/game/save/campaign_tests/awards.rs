//! Council objectives share one inventory, NPC table and checkpoint history.
use super::super::goblinwatch::take_from_chest;
use super::*;
use crate::mm6::{game::events::chest, screens::runtime::ScreenLayers};

fn verify(app: &mut App, award: u16, journal: i32) {
    reload(app);
    let world = app.world();
    assert!(!world.resource::<WorldState>().game_vars.has_qbit(journal));
    for character in &world.resource::<ActiveSave>().party.characters {
        assert!(character.has_award(award), "missing award {award}");
    }
}

pub(super) fn earn(app: &mut App) {
    // Lord Kilburn's shield.
    topic(app, 4, 10, 13, 11);
    visit(app, "outb2.odm");
    take_from_chest(app.world_mut(), 68, 1, 499);
    visit(app, "outd3.odm");
    topic(app, 4, 11, 16, 12);
    verify(app, 2, 86);

    // Gharik's Forge.
    visit(app, "oute2.odm");
    topic(app, 5, 51, 61, 52);
    visit(app, "d18.blv");
    pickups::search_chest(app.world_mut(), 48, 5, 433);
    visit(app, "oute2.odm");
    topic(app, 5, 52, 64, 54);
    verify(app, 3, 110);

    // Devil's Outpost.
    visit(app, "outc2.odm");
    topic(app, 6, 61, 74, 62);
    visit(app, "zdwj02.blv");
    assert!(!app.world().resource::<WorldState>().game_vars.has_qbit(184));
    pickups::recover_loot(app, &[(0, 506)]);
    assert!(app.world().resource::<WorldState>().game_vars.has_qbit(184));
    visit(app, "outc2.odm");
    topic(app, 6, 62, 77, 64);
    verify(app, 4, 113);
    assert!(!app.world().resource::<WorldState>().game_vars.has_qbit(184));

    // The Prince of Thieves.
    visit(app, "outc1.odm");
    topic(app, 16, 32, 41, 33);
    visit(app, "sewer.blv");
    map_event(app, 8);
    visit(app, "outc1.odm");
    topic(app, 16, 33, 44, 34);
    verify(app, 5, 98);

    // Price Fixing.
    visit(app, "outd1.odm");
    topic(app, 14, 79, 94, 80);
    fix_prices(app);
    visit(app, "outd1.odm");
    topic(app, 14, 80, 96, 81);
    verify(app, 6, 116);

    // End winter through the hermit's topic.
    visit(app, "outc1.odm");
    topic(app, 15, 87, 105, 88);
    visit(app, "outb1.odm");
    choose(app, 19, 96, 118);
    visit(app, "outc1.odm");
    topic(app, 15, 89, 107, 90);
    verify(app, 7, 120);
}

#[test]
#[ignore = "uses the installed campaign and NPC scripts"]
fn six_council_objectives_share_one_party() {
    let mut app = campaign();
    app.init_resource::<ScreenLayers>().add_message::<chest::Take>();
    topic(&mut app, 1, 1, 1, 2);
    topic(&mut app, 4, 9, 12, 10);
    earn(&mut app);
}
