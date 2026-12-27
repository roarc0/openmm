//! Player spell fans use integer MM6 angles, including the truncated step at Master.
use crate::{mm6::game::player::STANDING_HEIGHT, shared::coords::DIRECTION_RANGE};
use bevy::prelude::*;

// 423C18, 424532, 425136/4252A4 and 4294E0.
pub(crate) fn height(spell: u16) -> f32 {
    if spell == 92 {
        STANDING_HEIGHT / 2.
    } else {
        STANDING_HEIGHT / 3.
    }
}

/// Fire Blast follows the party's yaw and look angle even with a target (423CD2–423D08).
pub(crate) fn aim(spell: u16, forward: Vec3, target: Option<Vec3>) -> Vec3 {
    if spell == 8 {
        forward
    } else {
        target.and_then(Vec3::try_normalize).unwrap_or(forward)
    }
}

pub(crate) fn directions(aim: Vec3, count: usize) -> impl Iterator<Item = Vec3> {
    // 423B8F–423BC7 divides the 60-degree arc before stepping from its left edge.
    // Basic Poison Spray bypasses the division and fires one straight shot.
    const ARC: i32 = DIRECTION_RANGE as i32 * 60 / 360;
    let step = ARC / (count as i32 - 1).max(1);
    (0..count).map(move |i| {
        let offset = if count == 1 { 0 } else { i as i32 * step - ARC / 2 };
        Quat::from_rotation_y(offset as f32 * std::f32::consts::TAU / DIRECTION_RANGE) * aim
    })
}

#[test]
fn fire_blast_keeps_camera_pitch_while_other_fans_aim_at_the_target() {
    let forward = Vec3::new(0., 0.6, -0.8);
    for spell in [8, 15, 26, 92] {
        assert_eq!(aim(spell, forward, None), forward);
        let at = aim(spell, forward, Some(Vec3::X * 100.));
        assert_eq!(at, if spell == 8 { forward } else { Vec3::X });
        assert!(directions(at, 7).all(|dir| (dir.y - at.y).abs() < 1e-6));
    }
}

#[test]
#[ignore = "installed MM6 fan spellbooks and missile tables"]
fn fan_casts_keep_the_native_arc_across_masteries() {
    use super::{Flight, Player, PlayerSettings};
    use crate::mm6::game::{
        events::casting::{Command, learned_spell},
        save::ActiveSave,
    };

    for (skill, id) in [(12, 8), (13, 15), (14, 26), (20, 92)] {
        for (rank, flags) in [0, 64, 128].into_iter().enumerate() {
            let mut app = learned_spell(skill, 299 + id as u16, id, 200);
            let w = app.world_mut();
            w.resource_mut::<ActiveSave>().party.characters[0].skills[skill] = 8 | flags;
            w.spawn((
                Player,
                Transform::from_xyz(0., PlayerSettings::default().eye_height, 0.),
            ));
            w.write_message(Command::Begin { caster: 0, id });
            app.update();
            let w = app.world_mut();
            let mut offsets = Vec::new();
            for (tf, shot) in w.query::<(&Transform, &Flight)>().iter(w) {
                let v = shot.velocity;
                offsets.push(((-v.x).atan2(-v.z) * 2048. / std::f32::consts::TAU).round() as i32);
                assert_eq!(tf.translation.y, if id == 92 { 96. } else { 64. }, "spell {id}");
            }
            offsets.sort_unstable();
            let expected: &[i32] = match (id, rank) {
                (26, 0) => &[0],
                (26, 1) | (_, 0) => &[-170, 0, 170],
                (26, 2) | (_, 1) => &[-170, -85, 0, 85, 170],
                _ => &[-170, -114, -58, -2, 54, 110, 166],
            };
            assert_eq!(offsets, expected, "spell {id} rank {rank}");
        }
    }
}
