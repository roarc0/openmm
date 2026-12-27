//! Native NPC transactions, dispatched through the house action queue.
use super::{
    houses::HouseAction,
    reactions::{Cue, Reaction},
};
use crate::mm6::{
    assets::GameAssets,
    game::{actors::npc_dialogue::NpcProfile, player::party::Party, save::ActiveSave, state::state::GameVariables},
};
use openmm_data::{
    assets::{
        global_text::Label,
        house_services::{
            self, Membership, NativeOffer,
            lesson::{Lesson, Pupil},
        },
    },
    save::character::can_act,
};

pub(super) fn dialogue(
    action: HouseAction,
    npc: &mut NpcProfile,
    save: &mut ActiveSave,
    vars: &mut GameVariables,
    assets: &GameAssets,
    party: &mut Party,
    minutes: u64,
) -> Option<Reaction> {
    let services = &assets.data().houses.as_ref()?.services;
    let text = |id| assets.npctext()?.get(id).map(|t| t.text.clone());
    // MM6 0x496c90 previews the active pupil. 0x49699a rechecks the pupil on purchase.
    let index = party.active;
    match action {
        HouseAction::Offer(topic) if npc.topics.iter().any(|(id, _)| *id == topic) => {
            match services.offer(topic)? {
                NativeOffer::Lesson(lesson) => match promotion(lesson, index, party, save, vars, minutes) {
                    Ok(_) => {
                        npc.greeting_text = text(topic);
                        npc.invitation = lesson.invitation(&assets.data().text);
                    }
                    Err(id) => {
                        npc.greeting_text = text(id);
                        npc.invitation = None;
                    }
                },
                NativeOffer::Membership(offer) => {
                    let refusal = if !can_act(party.members[index].conditions) {
                        Some(house_services::INCAPACITATED)
                    } else if save.party.characters[index].has_guild_award(offer.award) {
                        Some(house_services::ALREADY_MEMBER)
                    } else if vars.gold < offer.fee {
                        Some(house_services::NOT_ENOUGH_GOLD)
                    } else {
                        None
                    };
                    npc.greeting_text = text(refusal.unwrap_or(offer.introduction));
                    npc.invitation = refusal.is_none().then(|| text(offer.invitation)).flatten();
                }
            }
            npc.offer = Some(topic);
        }
        HouseAction::Accept if npc.invitation.is_some() => {
            let topic = npc.offer.take()?;
            npc.invitation = None;
            let (_, label) = npc.topics.iter().find(|(id, _)| *id == topic)?;
            match services.offer(topic)? {
                NativeOffer::Lesson(lesson) => match teach(lesson, index, party, save, vars, assets, minutes) {
                    Ok(()) => {
                        npc.greeting_text = Some(format!("{}   {}", party.members[index].name, label));
                        return Some(Reaction::house(index, Cue::Mastery));
                    }
                    Err(id) => npc.greeting_text = text(id),
                },
                NativeOffer::Membership(offer) => {
                    if !can_act(party.members[party.active].conditions) {
                        npc.greeting_text = text(house_services::INCAPACITATED);
                        return None;
                    }
                    npc.greeting_text = match enroll(offer, party.active, save, vars) {
                        Ok(()) => {
                            npc.greeting_text = Some(format!(
                                "{}   −{} {}",
                                label,
                                offer.fee,
                                assets.data().text.get(Label::Gold).unwrap_or_default()
                            ));
                            return Some(Reaction::house(party.active, Cue::Membership));
                        }
                        Err(EnrollmentError::AlreadyMember) => text(house_services::ALREADY_MEMBER),
                        Err(EnrollmentError::Insufficient) => text(house_services::NOT_ENOUGH_GOLD),
                        Err(EnrollmentError::Invalid) => None,
                    };
                }
            }
        }
        _ => {}
    }
    None
}

fn teach(
    lesson: Lesson,
    index: usize,
    party: &mut Party,
    save: &mut ActiveSave,
    vars: &mut GameVariables,
    assets: &GameAssets,
    minutes: u64,
) -> Result<(), u16> {
    let next = promotion(lesson, index, party, save, vars, minutes)?;
    let member = &mut party.members[index];
    let saved = &mut save.party.characters[index];
    vars.gold -= lesson.fee;
    save.party.gold = vars.gold;
    saved.skills[lesson.skill] = next;
    member.skills[lesson.skill] = next;
    member.refresh_maxima(assets.data().growth.as_ref(), saved, minutes);
    Ok(())
}

fn promotion(
    lesson: Lesson,
    index: usize,
    party: &Party,
    save: &ActiveSave,
    vars: &GameVariables,
    minutes: u64,
) -> Result<u8, u16> {
    let member = &party.members[index];
    let saved = &save.party.characters[index];
    let pupil = Pupil {
        skill: member.skills[lesson.skill],
        class: member.class.id(),
        conditions: member.conditions,
        attributes: party.current_attributes(save, index, minutes),
        // 0x496faf / 0x496fcd include companions when checking Light and Dark.
        reputation: save.party.effective_reputation(&save.npcs, vars.reputation),
        fame: party.fame(),
        ..Default::default()
    }
    .with_record(saved);
    let next = lesson.promote(pupil)?;
    if vars.gold < lesson.fee {
        return Err(house_services::NOT_ENOUGH_GOLD);
    }
    Ok(next)
}

#[derive(Debug, PartialEq)]
enum EnrollmentError {
    Invalid,
    AlreadyMember,
    Insufficient,
}

#[test]
#[ignore = "uses the installed template and executable"]
fn enrollment_grants_the_whole_party_membership_for_one_fee() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::from_file(crate::mm6::game::save::slots::new_game_template()).unwrap();
    let offer = assets.data().houses.as_ref().unwrap().services.membership(381).unwrap();
    for c in &mut save.party.characters {
        c.reset_progression();
    }
    let mut vars = GameVariables {
        gold: 0,
        ..Default::default()
    };
    assert_eq!(
        enroll(offer, 0, &mut save, &mut vars),
        Err(EnrollmentError::Insufficient)
    );
    vars.gold = 200;
    enroll(offer, 0, &mut save, &mut vars).unwrap();
    assert!(save.party.characters.iter().all(|c| c.has_guild_award(offer.award)));
    assert_eq!(
        enroll(offer, 0, &mut save, &mut vars),
        Err(EnrollmentError::AlreadyMember)
    );
    assert_eq!((save.party.gold, vars.gold), (100, 100));
}
fn enroll(
    offer: Membership,
    index: usize,
    save: &mut ActiveSave,
    vars: &mut GameVariables,
) -> Result<(), EnrollmentError> {
    let member = save.party.characters.get_mut(index).ok_or(EnrollmentError::Invalid)?;
    if member.has_guild_award(offer.award) {
        return Err(EnrollmentError::AlreadyMember);
    }
    if vars.gold < offer.fee {
        return Err(EnrollmentError::Insufficient);
    }
    // MM6 0x496aad iterates all four characters after a single debit.
    for c in &mut save.party.characters {
        c.grant_guild_award(offer.award);
    }
    vars.gold -= offer.fee;
    save.party.gold = vars.gold;
    Ok(())
}

#[test]
#[ignore = "requires installed MM6 dialogue and character data"]
fn staff_lesson_uses_native_topic_checks_pupil_and_charges_once() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::from_file(crate::mm6::game::save::slots::new_game_template()).unwrap();
    let mut party = Party::default();
    let mut vars = GameVariables {
        gold: 1999,
        ..Default::default()
    };
    let mut npc = NpcProfile {
        id: 40,
        topics: vec![(200, assets.npctopic().unwrap().get(200).unwrap().topic.clone())],
        ..Default::default()
    };
    party.active = 2;
    party.members[2].skills[0] = 4;
    let mut act = |cmd, vars: &mut GameVariables, npc: &mut NpcProfile| {
        dialogue(cmd, npc, &mut save, vars, &assets, &mut party, 0)
    };
    for gold in [1999, 4000, 2000] {
        vars.gold = gold;
        assert!(act(HouseAction::Offer(200), &mut vars, &mut npc).is_none());
        assert_eq!(
            npc.invitation.as_deref(),
            (gold == 4000).then_some("Become Expert in Staff for 2000 gold")
        );
        let response = act(HouseAction::Accept, &mut vars, &mut npc);
        if gold == 4000 {
            assert_eq!(response.unwrap().member, 2);
            assert_eq!(vars.gold, 2000);
        } else {
            assert!(response.is_none());
            assert_eq!(vars.gold, gold);
            let id = if gold == 1999 { 260 } else { 265 };
            assert_eq!(
                npc.greeting_text.as_ref(),
                Some(&assets.npctext().unwrap().get(id).unwrap().text)
            );
        }
    }
    assert_eq!(party.members[2].skills[0], 0x44);
    assert_eq!(save.party.characters[2].skills[0], 0x44);
    assert_eq!(save.party.gold, 2000);
}
