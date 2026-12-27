//! Opt-in MM6 route comparison samples. All times are party ticks and positions are native feet.
use super::{Actor, MonsterAiMode};
use crate::mm6::game::{
    player::{Player, party::Party},
    save::actors::Origin,
    state::GameTime,
};
use bevy::prelude::*;

pub(super) fn sample(
    clock: Res<GameTime>,
    party: Res<Party>,
    actors: Query<(&Actor, &Transform, &MonsterAiMode, &Origin)>,
    player: Single<&Transform, With<Player>>,
    mut last: Local<Option<u64>>,
) {
    let ticks = clock.ticks();
    if last.is_some_and(|t| ticks.checked_sub(t).is_some_and(|delta| delta < 4)) {
        return;
    }
    *last = Some(ticks);
    let hp = party.members.each_ref().map(|m| m.hp);
    info!("TRACE party {ticks} {hp:?}");
    for (a, tf, mode, id) in &actors {
        let Origin::Generated(i) = id else { continue };
        let p = tf.translation;
        if p.distance(player.translation) > 2200. {
            continue;
        }
        info!(
            "TRACE enemy {ticks} {i} {:.0} {:.0} {:.0} {mode:?} {:.0} {:.0}",
            p.x,
            -p.z,
            p.y - a.sprite_half_height,
            a.attack_timer * 128.,
            a.attack_anim_remaining * 128.
        );
    }
}
