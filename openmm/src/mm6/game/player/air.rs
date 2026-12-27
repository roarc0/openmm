//! Jump uses the normal collision sweep. Track spell flight separately from debug Home flight.
use super::{Player, PlayerKeyBindings, PlayerPhysics, PlayerSettings, party::Party};
use crate::mm6::game::{
    save::ActiveSave,
    state::{GameTime, WorldState},
};
use bevy::prelude::*;
use openmm_data::save::{buffs::PartyBuff, travel::FLIGHT_UPKEEP};

#[test]
fn jump_requires_support_and_keeps_heading() {
    let mut p = PlayerPhysics {
        vertical_velocity: 0.,
        on_ground: true,
    };
    let mut air = AirMagic::default();
    let settings = PlayerSettings::default();
    assert!(air.jump(&Transform::IDENTITY, &mut p, &settings));
    assert!(p.vertical_velocity > settings.jump_velocity);
    assert!(!air.jump(&Transform::IDENTITY, &mut p, &settings));
    assert!(air.leap.z < 0.);
    assert_eq!(air.leap.x, 0.);
}
#[derive(Resource, Default)]
pub(crate) struct AirMagic {
    pub(super) leap: Vec3,
    pub(super) feather: bool,
    launch: bool,
    paid: u64,
}
impl AirMagic {
    pub(crate) fn jump(&mut self, tf: &Transform, p: &mut PlayerPhysics, s: &PlayerSettings) -> bool {
        if !p.on_ground {
            return false;
        }
        // Scale the higher jump to this engine's gravity and keep 60 feet of horizontal travel.
        let duration = 1.;
        p.vertical_velocity = s.gravity * duration * 0.5;
        p.on_ground = false;
        self.leap = (tf.forward().as_vec3() * Vec3::new(1., 0., 1.)).normalize_or_zero() * (60. * 32. / duration);
        true
    }
    pub(crate) fn takeoff(&mut self, now: u64) {
        self.launch = true;
        self.paid = now;
    }
}
pub(super) fn clear(mut air: ResMut<AirMagic>, mut world: ResMut<WorldState>, clock: Res<GameTime>) {
    world.player.fly_mode = world.game_vars.flying;
    *air = AirMagic {
        paid: clock.total_minutes(),
        ..default()
    };
}
pub(super) fn update(
    mut air: ResMut<AirMagic>,
    mut world: ResMut<WorldState>,
    clock: Res<GameTime>,
    mut save: ResMut<ActiveSave>,
    mut party: ResMut<Party>,
    mut players: Query<&mut PlayerPhysics, With<Player>>,
    (keys, bindings): (Res<ButtonInput<KeyCode>>, Res<PlayerKeyBindings>),
) {
    let Ok(mut physics) = players.single_mut() else { return };
    let now = clock.total_minutes();
    if physics.on_ground {
        air.leap = Vec3::ZERO;
    }
    air.feather = save.party.buff(PartyBuff::FeatherFall, now).is_some();
    let flight = save
        .party
        .buff(PartyBuff::Fly, now)
        .filter(|_| save.map_name.is_outdoor());
    let start = (std::mem::take(&mut air.launch) || keys.any_just_pressed(bindings.fly_up.iter().copied()))
        && !keys.any_just_pressed(bindings.land.iter().copied());
    if !world.game_vars.flying && !start {
        return;
    }
    if let Some(buff) = flight {
        if let Some(i) = buff.caster {
            if world.game_vars.flying && !physics.on_ground {
                let drain = now.saturating_sub(air.paid) / FLIGHT_UPKEEP;
                if drain > 0 {
                    let member = &mut party.members[i];
                    member.sp = member.sp.saturating_sub(drain.min(i16::MAX as u64) as i16).max(0);
                    save.party.characters[i].sp = i32::from(member.sp);
                    air.paid += drain * FLIGHT_UPKEEP;
                }
            }
            if party.members[i].sp <= 0 {
                if world.game_vars.flying {
                    world.player.fly_mode = false;
                    world.game_vars.flying = false;
                }
                return;
            }
        }
        if start && !world.game_vars.flying {
            air.paid = now;
            world.game_vars.flying = true;
            physics.on_ground = false;
            world.player.fly_mode = true;
        } else if physics.on_ground || !world.player.fly_mode {
            world.game_vars.flying = false;
            world.player.fly_mode = false;
        }
    } else if world.game_vars.flying {
        world.player.fly_mode = false;
        world.game_vars.flying = false;
    }
}
