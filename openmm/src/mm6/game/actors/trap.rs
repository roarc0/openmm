//! Map EVT casts use world coordinates and do not consume player mana or recovery.
use super::{
    damage::wound,
    projectile::{self, Arrival, Payload},
};
use crate::mm6::{
    assets::GameAssets,
    game::{
        events::reactions::Reaction,
        map::coords::mm6_position_to_bevy,
        player::{
            Player,
            party::{Party, creation::SplitMix64},
        },
        save::ActiveSave,
        state::GameTime,
    },
};
use bevy::prelude::*;
use openmm_data::{GameData, assets::spells::trap::EventSpell, evt::GameEvent, save::character::SaveCharacter};

#[test]
fn trap_aim_converts_coordinates_and_samples_the_party_only_for_zero_destination() {
    let party = Vec3::new(1., 2., 3.);
    assert_eq!(aim([0; 3], party), party);
    assert_eq!(aim([-1664, 4416, 120], party), Vec3::new(-1664., 120., -4416.));
    assert_eq!(position([0; 3]), Vec3::ZERO);
}

fn position([x, y, z]: [i32; 3]) -> Vec3 {
    mm6_position_to_bevy(x, y, z).into()
}
/// 0x43eb08 treats zero destination as the current party eye position.
fn aim(to: [i32; 3], eye: Vec3) -> Vec3 {
    if to == [0; 3] { eye } else { position(to) }
}

pub(crate) fn fire(
    commands: &mut Commands,
    event: &GameEvent,
    data: &GameData,
    eye: Vec3,
    party: &mut Party,
    save: &mut ActiveSave,
    now: u64,
) -> Option<u32> {
    let GameEvent::CastSpell {
        spell_id,
        skill_mastery,
        skill_level,
        from_x,
        from_y,
        from_z,
        to_x,
        to_y,
        to_z,
    } = event
    else {
        return None;
    };
    let (sound, effect) = data.casting.event_spell(*spell_id, *skill_mastery, *skill_level)?;
    let start = position([*from_x, *from_y, *from_z]);
    match effect {
        EventSpell::Boon(boon) => {
            let conditions = party.members.each_ref().map(|member| member.conditions);
            boon.apply(&mut save.party, None, conditions, now);
        }
        EventSpell::Curse => {
            // 0x43f962 checks 4096 units before visiting all four records.
            if eye.distance(start) > 4096. {
                return None;
            }
            for (i, m) in party.members.iter_mut().enumerate() {
                m.conditions |= 1;
                save.party.characters[i].sync_conditions(m.conditions, now);
            }
        }
        EventSpell::Bolt(bolt) => {
            let object = data.projectiles.spell(bolt.id)?;
            let target = aim([*to_x, *to_y, *to_z], eye);
            let dir = (target - start).normalize_or_zero();
            if dir == Vec3::ZERO {
                return None;
            }
            let n = bolt.shots();
            let obj = data.projectiles.get(object)?;
            let travel = f32::from(obj.speed) * obj.seconds();
            for i in 0..n {
                let yaw = if n == 1 {
                    0.
                } else {
                    (i as f32 / (n - 1) as f32 - 0.5) * std::f32::consts::FRAC_PI_3
                };
                let end = start + Quat::from_rotation_y(yaw) * dir * travel;
                projectile::launch(commands, data, object, start, end, Payload::Trap(bolt));
            }
        }
    }
    Some(sound)
}

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct TrapTargets<'w, 's> {
    player: Query<'w, 's, &'static Transform, With<Player>>,
    cover: crate::mm6::game::actors::target::CombatCover<'w>,
    party: ResMut<'w, Party>,
    save: ResMut<'w, ActiveSave>,
}

pub(super) fn landed(
    mut arrivals: MessageReader<Arrival>,
    TrapTargets {
        player,
        mut cover,
        mut party,
        mut save,
    }: TrapTargets,
    assets: Res<GameAssets>,
    clock: Res<GameTime>,
    mut reactions: MessageWriter<Reaction>,
    mut random: Local<Option<SplitMix64>>,
) {
    let Ok(player) = player.single() else { return };
    let data = assets.data();
    let now = clock.total_minutes();
    for a in arrivals.read() {
        let Payload::Trap(bolt) = a.payload else { continue };
        let Some(spell) = data.spells_table.as_ref().and_then(|db| db.get(bolt.id)) else {
            continue;
        };
        let rng = random.get_or_insert_with(SplitMix64::seeded);
        let mut affected = [false; 4];
        if let Some(radius) = bolt.radius() {
            if !cover.blast_reaches_party(player.translation, a.point, f32::from(radius)) {
                continue;
            }
            affected.fill(true);
        } else if let Some(preference) = bolt.monster {
            let party_data = std::array::from_fn(|i| {
                let c = &save.party.characters[i];
                (c.class, c.sex, party.members[i].conditions)
            });
            if let Some(i) = preference.target(party_data, rng.next_u64()) {
                affected[i] = true;
            }
        } else {
            // Non-area trap arrivals are emitted only on party contact.
            let mut candidates = party
                .members
                .iter()
                .enumerate()
                .filter(|(_, m)| m.hp > 0 && SaveCharacter::can_receive_healing(m.conditions));
            let n = candidates.clone().count();
            let Some((i, _)) = candidates.nth(rng.index(n)) else {
                continue;
            };
            affected[i] = true;
        }
        for (i, hit) in affected.into_iter().enumerate() {
            if !hit || !SaveCharacter::can_receive_healing(party.members[i].conditions) {
                continue;
            }
            if bolt.paralyzes() {
                let member = &mut party.members[i];
                let c = save.party.protected(i, now);
                if c.fails_magic_save(data.growth.as_ref(), rng.next_u64()) {
                    member.conditions |= 1 << 12;
                    save.party.characters[i].sync_conditions(member.conditions, now);
                }
                continue;
            }
            let raw = bolt.damage(party.members[i].hp, || rng.next_u64());
            let amount = save.party.resist_spell(
                &save.npcs,
                i,
                now,
                data.growth.as_ref(),
                spell.resistance.as_str(),
                raw,
                || rng.next_u64(),
            );
            if amount > 0 {
                reactions.write(wound(&mut party, &mut save, i, amount, now));
            }
        }
    }
}
