//! Temple of Baa key chain. All points below are horizontal engine coordinates.
//! The party must recover each key before its door script consumes it.
use super::{walk::Walker, *};

use Step::*;
#[derive(Clone, Copy)]
enum Step {
    To(i32, i32),
    Press(u16),
    Chest(u16, u8, u16),
    Unlock(u16, u16),
}

fn perform(w: &mut World, walker: &mut Walker, eye: &mut Vec3, steps: &[Step]) {
    for &step in steps {
        match step {
            To(x, z) => *eye = walker.towards(w, vec2(x as f32, z as f32)),
            Chest(event, index, item) => {
                let hit = inside::aimed_event(w, *eye, event);
                take_from_chest(w, hit, index, item);
                inside::close_chest(w);
            }
            Press(event) | Unlock(event, _) => {
                if let Unlock(_, key) = step {
                    assert!(owns(w, key), "missing key {key}");
                }
                inside::button(w, *eye, event);
                if let Unlock(_, key) = step {
                    assert!(!owns(w, key), "key {key} not consumed");
                }
                let seconds = w
                    .resource::<BlvDoors>()
                    .doors
                    .iter()
                    .filter(|d| d.state == DoorState::Closing)
                    .map(|d| d.move_length as f32 / d.close_speed as f32)
                    .fold(0., f32::max);
                if seconds > 0. {
                    w.resource_mut::<Time>()
                        .advance_by(std::time::Duration::from_secs_f32(seconds + 1. / 60.));
                    w.run_system_once(indoor::door_animation_system).unwrap();
                }
            }
        }
    }
}

const ALTAR: &[Step] = &[
    To(-14000, -120),
    Press(15),
    To(-11000, -120),
    To(-11000, -1040),
    To(-9984, -1040),
    Press(22),
    To(-8800, -1040),
    To(-8800, -128),
    Press(19),
    To(-8800, 920),
    To(-11000, 920),
    To(-11000, -128),
    Press(21),
    To(-11000, 920),
    To(-9984, 920),
    Press(20),
    To(-9984, 340),
    Chest(23, 0, 555),
    To(-9984, 920),
    To(-11000, 920),
    To(-11000, -1040),
    To(-9984, -1040),
];
const NORTH: &[Step] = &[
    To(-9984, -3968),
    Press(8),
    To(-9984, -4320),
    To(-11776, -4320),
    To(-11776, -4960),
    Unlock(9, 555),
    To(-11776, -5312),
    To(-12224, -5312),
    To(-12224, -5820),
    Chest(30, 4, 563),
    To(-12224, -5312),
    To(-11776, -5312),
    To(-11776, -4320),
    To(-9984, -4320),
    To(-9984, -1040),
];
const SOUTH: &[Step] = &[
    To(-11000, -1040),
    To(-11000, 920),
    To(-9984, 920),
    To(-9984, 3080),
    Press(7),
    To(-9984, 5040),
    Press(4),
    To(-9984, 5870),
    To(-10240, 5870),
    To(-10240, 6420),
    To(-10496, 6420),
    To(-10496, 6900),
    To(-10752, 6900),
    To(-10752, 7424),
    To(-11520, 7424),
    To(-11520, 6740),
    Press(32),
    To(-11520, 7424),
    To(-10752, 7424),
    To(-10752, 6900),
    To(-10496, 6900),
    To(-10496, 6420),
    To(-10240, 6420),
    To(-10240, 5870),
    To(-9984, 5870),
    To(-9984, 4864),
    To(-9560, 4864),
    Unlock(5, 556),
    To(-8600, 4864),
    Chest(27, 1, 561),
    To(-9984, 4864),
    To(-9984, 920),
    To(-11000, 920),
    To(-11000, -1040),
    To(-9984, -1040),
    To(-9984, -4320),
    To(-8064, -4320),
    To(-8064, -4960),
    Unlock(10, 561),
    To(-8064, -5840),
    Chest(29, 3, 562),
    To(-8064, -4320),
    To(-9984, -4320),
    To(-9984, -1040),
    To(-11000, -1040),
    To(-11000, 920),
    To(-9984, 920),
    To(-9984, 4864),
    To(-10400, 4864),
    Unlock(6, 562),
    To(-11280, 4864),
    Chest(28, 2, 558),
    To(-9984, 4864),
    To(-9984, 920),
    To(-8800, 920),
    To(-8800, -128),
];
// Cross the sanctuary, climb behind the altar and circle the upper gallery.
const GALLERY: &[Step] = &[
    To(-6784, -128),
    Press(17),
    To(-6260, -128),
    Press(11),
    To(-1792, -128),
    To(-1792, -2440),
    To(-3840, -2440),
    To(-3840, -128),
    To(-768, -128),
    To(5000, -128),
    To(5000, -960),
    To(6350, -960),
    To(6350, 128),
    To(6656, 128),
    Unlock(1, 558),
    To(8320, 128),
    To(8320, -5760),
    To(2944, -5760),
    To(2944, -4360),
    To(-128, -4360),
    Unlock(3, 563),
    To(-128, -6000),
    To(-912, -6000),
    To(-912, -6340),
];

pub(super) fn retrieve_chime(w: &mut World) {
    inside::prepare(w);
    let mut eye = w.resource::<ActiveSave>().spawn_position + Vec3::Y * w.resource::<PlayerSettings>().eye_height;
    let mut walker = Walker::new(w, eye);
    for route in [ALTAR, NORTH, SOUTH, GALLERY, &[Chest(31, 5, 475)]] {
        perform(w, &mut walker, &mut eye, route);
    }
    let end = walker.finish(w);
    inside::record(w, end, Vec3::NEG_Z);
}
pub(super) fn leave(w: &mut World) {
    inside::prepare(w);
    let mut eye = w.resource::<ActiveSave>().spawn_position + Vec3::Y * w.resource::<PlayerSettings>().eye_height;
    assert!(eye.xz().distance(vec2(-912., -6340.)) < 15.);
    let mut walker = Walker::new(w, eye);
    for step in GALLERY.iter().rev() {
        if let To(..) = step {
            perform(w, &mut walker, &mut eye, std::slice::from_ref(step));
        }
    }
    perform(
        w,
        &mut walker,
        &mut eye,
        &[
            To(-8800, -128),
            To(-8800, -1040),
            To(-11000, -1040),
            To(-11000, -120),
            To(-15592, -120),
        ],
    );
    walker.finish(w);
    inside::button(w, eye, 50);
    inside::unload(w);
}
