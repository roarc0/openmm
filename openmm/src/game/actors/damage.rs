//! Runtime consequences of primary monster attacks and lethal player damage.
use super::projectile::{self, Arrival, Payload};
use crate::{
    assets::GameAssets,
    game::{
        events::reactions::{Kind, Reaction},
        map::indoor::OccluderFaces,
        player::party::{Party, creation::SplitMix64, skills::Skill},
        save::ActiveSave,
        state::GameTime,
    },
};
use bevy::{ecs::system::SystemParam, prelude::*};
use openmm_data::assets::monsters::combat::{Combat, DAMAGED, kill_shares, rewarded_experience};

#[derive(Component)]
pub(crate) struct Enemy(pub Combat);

#[test]
#[ignore = "uses the installed MM6 monster and equipment tables"]
fn damage_reaches_the_intended_face_and_xp_is_shared() {
    use crate::game::save::slots::new_game_template;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::from_file(new_game_template()).unwrap();
    let mut party = Party::default();
    for m in &mut party.members {
        m.hp = 50;
        m.skills.fill(0);
        m.conditions = 0;
        m.experience = 0;
    }
    let goblin = Enemy(assets.data().monsters.get("Goblin", 1).unwrap().combat());
    let result = wound(&mut party, &mut save, 2, 7, 10);
    assert_eq!(result.member, 2);
    assert!(matches!(result.kind, Kind::Animation(24)));
    assert_eq!(party.members[2].hp, 43);
    assert_eq!(save.party.characters[2].hp, 43);
    assert_eq!(party.members[1].hp, 50);
    reward(&goblin, &mut party, &mut save);
    assert_eq!(party.members[2].experience, 14);
    assert_eq!(save.party.characters[2].experience, 14);
}

pub(super) fn reward(enemy: &Enemy, party: &mut Party, save: &mut ActiveSave) {
    let shares = kill_shares(
        enemy.0.experience,
        party.members.each_ref().map(|m| m.conditions),
        party.members.each_ref().map(|m| m.skills[Skill::Learning as usize]),
        save.party.experience_bonus(&save.npcs),
    );
    for (i, gain) in shares.into_iter().enumerate() {
        if gain > 0 {
            let member = &mut party.members[i];
            member.experience = rewarded_experience(member.experience, gain);
            save.party.characters[i].experience = member.experience;
        }
    }
}

pub(crate) fn wound(party: &mut Party, save: &mut ActiveSave, i: usize, amount: i16, minutes: u64) -> Reaction {
    let member = &mut party.members[i];
    let c = &mut save.party.characters[i];
    c.hp = i32::from(member.hp);
    c.wound(amount, &mut member.conditions, minutes);
    member.hp = c.hp.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
    Reaction {
        member: i,
        kind: Kind::Animation(DAMAGED),
    }
}

#[derive(SystemParam)]
pub(super) struct Incoming<'w, 's> {
    party: ResMut<'w, Party>,
    save: ResMut<'w, ActiveSave>,
    assets: Res<'w, GameAssets>,
    clock: Res<'w, GameTime>,
    reactions: MessageWriter<'w, Reaction>,
    walls: Option<ResMut<'w, OccluderFaces>>,
    random: Local<'s, Option<SplitMix64>>,
}

enum Source<'a> {
    Melee(&'a Enemy),
    Missile(openmm_data::assets::monsters::combat::Missile),
}

pub(super) fn landed(mut arrivals: MessageReader<Arrival>, mut incoming: Incoming) {
    for shot in arrivals.read() {
        if let Payload::Monster(m, divisor) = shot.payload {
            incoming.hit(Source::Missile(m), divisor);
        }
    }
}
impl Incoming<'_, '_> {
    pub fn attempt(
        &mut self,
        enemy: &Enemy,
        actor: &super::Actor,
        from: Vec3,
        to: Vec3,
        melee: bool,
        commands: &mut Commands,
    ) -> bool {
        let delta = to - from;
        let distance = delta.length();
        if let Some(walls) = &mut self.walls
            && distance > 0.
            && walls.min_hit_t_max(from, delta / distance, distance) < distance
        {
            return false;
        }
        let rng = self.random.get_or_insert_with(SplitMix64::seeded);
        let divisor = actor.effects.shrink(self.clock.ticks());
        let roll = rng.next_u64();
        if actor.effects.cursed(self.clock.ticks())
            && (melee || enemy.0.missile(roll).is_some())
            && rng.next_u64() % 2 == 0
        {
            return true;
        }
        if let Some(missile) = enemy.0.missile(roll) {
            projectile::launch(
                commands,
                self.assets.data(),
                missile.id,
                from,
                to,
                Payload::Monster(missile, divisor),
            );
        } else if melee {
            self.hit(Source::Melee(enemy), divisor);
        } else {
            return false;
        }
        true
    }
    fn hit(&mut self, source: Source<'_>, divisor: i16) {
        let data = self.assets.data();
        let (Some(db), Some(growth)) = (&data.items_table, &data.growth) else {
            return;
        };
        let rng = self.random.get_or_insert_with(SplitMix64::seeded);
        let mut targets = self.party.members.iter().enumerate().filter(|(_, m)| {
            m.hp > 0 && openmm_data::save::character::SaveCharacter::can_receive_healing(m.conditions)
        });
        let n = targets.clone().count();
        let Some((i, _)) = targets.nth(rng.index(n)) else {
            return;
        };
        let now = self.clock.total_minutes();
        let c = self.save.party.protected(i, now);
        let armor = c.armor_class(db, growth);
        let amount = match source {
            Source::Melee(enemy) => enemy.0.damage(armor, || rng.next_u64()),
            Source::Missile(missile) => missile.damage(&c, armor, growth, now, || rng.next_u64()),
        };
        if let Some(amount) = amount.map(|n| n / divisor).filter(|n| *n > 0) {
            let reaction = wound(&mut self.party, &mut self.save, i, amount, self.clock.total_minutes());
            self.reactions.write(reaction);
        }
    }
}
