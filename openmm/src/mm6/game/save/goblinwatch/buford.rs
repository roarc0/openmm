//! Continue Janice's rewarded save with Buford's quest before taking the coach.
use super::*;

const BUFORD: i32 = 207;
const PROOF: u16 = 481;

fn visit(w: &mut World, door: u16) -> Vec<u16> {
    local(w, door);
    let house = w.resource::<crate::mm6::game::ui::HouseProfile>();
    assert_eq!(house.id, 470);
    assert!(house.residents.iter().any(|(id, _)| *id == BUFORD));
    if w.resource::<UiState>().mode == UiMode::Building {
        w.resource_mut::<EventQueue>().speak_to(BUFORD);
        w.run_system_once(process_events).unwrap();
    }
    let npc = w.resource::<NpcProfile>();
    assert_eq!(npc.id, BUFORD);
    npc.topics.iter().map(|topic| topic.0).collect()
}

pub(super) fn complete(mut w: World, copies: &mut Copies) -> World {
    let door = sorpigal::to_buford(&mut w);
    assert_eq!(visit(&mut w, door)[0], 308);
    topic(&mut w, 308, 321);
    assert!(!owns(&w, PROOF));
    topic(&mut w, 309, 322);
    assert!(w.resource::<WorldState>().game_vars.has_qbit(130));
    w = reload(w, copies);
    let entrance = sorpigal::to_temple(&mut w);
    local(&mut w, entrance);
    cross(&mut w, "d02.blv");
    export(&w, "abandoned-temple");
    temple::round_trip(&mut w, queen::defeat);
    inside::unload(&mut w);
    cross(&mut w, "oute3.odm");
    // Discard the running world. Only the OUTE3 archive retains the D02 actor delta.
    w = reload(w, copies);
    let temple = MapName::try_from("d02.blv").unwrap();
    let roster = w.resource::<ActiveSave>().actors_on(&temple).unwrap();
    assert!(roster[&actors::Origin::Placed(0)].removed);
    assert!(owns(&w, PROOF));
    export(&w, "spider-proof");
    let door = sorpigal::return_to_buford(&mut w);
    assert_eq!(visit(&mut w, door)[0], 309);
    let before = &w.resource::<WorldState>().game_vars;
    assert_eq!(before.item_count(PROOF.into()), 1);
    let gold = before.gold;
    let xp = w.resource::<Party>().members.each_ref().map(|m| m.experience);
    topic(&mut w, 309, 323);
    w = reload(w, copies);
    assert_eq!(visit(&mut w, door), [381]);
    let vars = &w.resource::<WorldState>().game_vars;
    assert_eq!(vars.gold, gold + 1000);
    assert!(!vars.has_qbit(130));
    assert_eq!(vars.item_count(PROOF.into()), 0);
    assert!(!owns(&w, PROOF));
    for (i, c) in w.resource::<ActiveSave>().party.characters.iter().enumerate() {
        assert!(c.has_award(42) && c.has_award(53));
        assert_eq!(c.experience, xp[i] + 3000);
    }
    export(&w, "buford-reward");
    let hall = sorpigal::to_hall(&mut w);
    assert_eq!(hall, 28);
    w
}

// Branch from the paid checkpoint so the onward campaign keeps its original clock.
pub(super) fn revisit(mut w: World, copies: &mut Copies) {
    let gold = w.resource::<WorldState>().game_vars.gold;
    let xp = w.resource::<Party>().members.each_ref().map(|m| m.experience);
    let door = sorpigal::to_buford(&mut w);
    assert_eq!(visit(&mut w, door), [381]);
    let entrance = sorpigal::to_temple(&mut w);
    local(&mut w, entrance);
    cross(&mut w, "d02.blv");
    temple::round_trip(&mut w, |w, _| queen::verify_removed(w));
    inside::unload(&mut w);
    cross(&mut w, "oute3.odm");
    let mut w = reload(w, copies);
    let door = sorpigal::return_to_buford(&mut w);
    assert_eq!(visit(&mut w, door), [381]);
    assert!(!owns(&w, PROOF));
    assert!(!w.resource::<WorldState>().game_vars.has_qbit(130));
    assert_eq!(w.resource::<WorldState>().game_vars.gold, gold);
    assert_eq!(w.resource::<Party>().members.each_ref().map(|m| m.experience), xp);
}
