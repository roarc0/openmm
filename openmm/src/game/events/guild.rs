//! NPC topics 381–397 are native membership offers in MM6 (0x4994a0).
use super::houses::HouseAction;
use crate::{
    assets::GameAssets,
    game::{actors::npc_dialogue::NpcProfile, save::ActiveSave, state::state::GameVariables},
};
use openmm_data::assets::{global_text::Label, house_services::Membership};

pub(super) fn dialogue(
    action: HouseAction,
    npc: &mut NpcProfile,
    save: &mut ActiveSave,
    vars: &mut GameVariables,
    assets: &GameAssets,
) {
    let Some(db) = assets.data().houses.as_ref() else {
        return;
    };
    let text = |id| assets.npctext()?.get(id).map(|t| t.text.clone());
    match action {
        HouseAction::Membership(topic) if npc.topics.iter().any(|(id, _)| *id == topic) => {
            let Some(offer) = db.services.membership(topic) else {
                return;
            };
            npc.greeting_text = text(offer.introduction);
            npc.invitation = text(offer.invitation);
            npc.candidates = save.party.characters.each_ref().map(|c| c.name.clone());
            npc.membership = Some(offer);
        }
        HouseAction::Join(index) => {
            let Some(offer) = npc.membership.take() else { return };
            npc.invitation = None;
            npc.greeting_text = match enroll(offer, index, save, vars) {
                Ok(()) => Some(format!(
                    "{}   −{} {}",
                    npc.name,
                    offer.fee,
                    assets.data().text.get(Label::Gold).unwrap_or_default()
                )),
                Err(EnrollmentError::AlreadyMember) => text(137),
                Err(EnrollmentError::Insufficient) => assets.data().text.get(Label::Insufficient).map(str::to_owned),
                Err(EnrollmentError::Invalid) => None,
            };
        }
        _ => {}
    }
}
#[derive(Debug, PartialEq)]
enum EnrollmentError {
    Invalid,
    AlreadyMember,
    Insufficient,
}

#[test]
#[ignore = "uses the installed template and executable"]
fn enrollment_is_personal_and_charged_once() {
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::from_file(crate::game::save::slots::new_game_template()).unwrap();
    let offer = assets.data().houses.as_ref().unwrap().services.membership(381).unwrap();
    save.party.characters[0] =
        openmm_data::save::character::SaveCharacter::parse(&[0; openmm_data::save::character::CHARACTER_SIZE]);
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
    member.grant_guild_award(offer.award);
    vars.gold -= offer.fee;
    save.party.gold = vars.gold;
    Ok(())
}
