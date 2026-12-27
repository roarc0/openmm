//! A chest clears immediately, but the object hurts the party only when
//! its animation expires. Telekinesis can trigger it from a safe distance.
use super::*;
use crate::mm6::game::{actors::projectile, player::Player, state::GameTime};
use disarm::Trap;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct Blast {
    trap: Trap,
    center: [f32; 3],
    raw: i16,
    age: f32,
    #[serde(skip)]
    visible: bool,
}

impl Blast {
    pub(super) fn new(eye: Vec3, source: Vec3, dice: u8, rng: &mut SplitMix64) -> Self {
        let toward = eye - source;
        let offset = if toward.length() < 256. {
            toward * 0.25
        } else {
            toward.normalize() * 256.
        };
        Self {
            trap: Trap::ALL[rng.index(4)],
            center: (source + offset).to_array(),
            raw: Trap::damage(dice, |n| rng.index(n)),
            age: 0.,
            visible: false,
        }
    }

    fn reaches(&self, eye: Vec3) -> bool {
        let distances = (eye - Vec3::from(self.center)).abs().as_uvec3().to_array();
        openmm_data::utils::approximate_distance(distances) <= 1024
    }
}

// 48688B–486902 checks the original opener at playback time.
fn warn_if_able(party: &Party, member: usize, reactions: &mut MessageWriter<Reaction>) {
    if let Some(m) = party.members.get(member)
        && openmm_data::save::character::can_act(m.conditions)
    {
        reactions.write(Reaction {
            member,
            kind: Kind::Animation(5),
        });
    }
}

#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct Targets<'w, 's> {
    clock: Option<Res<'w, GameTime>>,
    save: ResMut<'w, ActiveSave>,
    party: ResMut<'w, Party>,
    player: Query<'w, 's, &'static Transform, With<Player>>,
}

pub(crate) fn advance(
    mut commands: Commands,
    time: Res<Time>,
    Targets {
        clock,
        mut save,
        mut party,
        player,
    }: Targets,
    assets: Res<GameAssets>,
    mut reactions: MessageWriter<Reaction>,
    mut random: Local<Option<SplitMix64>>,
) {
    let Ok(tf) = player.single() else { return };
    if !save.has_trap_warning() && save.blasts().is_empty() {
        return;
    }
    let data = assets.data();
    let now = clock.as_ref().map_or_else(
        || save.party.ticks() / openmm_data::utils::time::TICKS_PER_MINUTE,
        |c| c.total_minutes(),
    );
    let mut pending = std::mem::take(save.blasts_mut());
    pending.retain_mut(|blast| {
        let (id, element) = blast.trap.descriptor();
        blast.age += time.delta_secs();
        if data.projectiles.get(id).is_some_and(|obj| blast.age < obj.seconds()) {
            if !blast.visible {
                projectile::flash(&mut commands, id, blast.center.into(), blast.age);
                blast.visible = true;
            }
            return true;
        }
        if blast.reaches(tf.translation) {
            let rng = random.get_or_insert_with(SplitMix64::seeded);
            for i in 0..4 {
                if !SaveCharacter::can_receive_healing(party.members[i].conditions) {
                    continue;
                }
                let perception = party.members[i].skills[openmm_data::skills::Skill::Perception as usize];
                if openmm_data::save::inventory::equipment::disarm::avoids_blast(perception, || rng.next_u64()) {
                    reactions.write(Reaction {
                        member: i,
                        kind: Kind::Animation(6),
                    });
                    continue;
                }
                let damage =
                    save.party
                        .resist_spell(&save.npcs, i, now, data.growth.as_ref(), element, blast.raw, || {
                            rng.next_u64()
                        });
                if damage > 0 {
                    reactions.write(wound(&mut party, &mut save, i, damage, now));
                }
            }
        }
        false
    });
    *save.blasts_mut() = pending;
    if let Some(member) = save.advance_trap_warning(time.delta()) {
        warn_if_able(&party, member, &mut reactions);
    }
}

#[test]
fn remote_trap_checks_eye_at_expiry() {
    let blast = Blast::new(Vec3::ZERO, Vec3::X * 1500., 0, &mut SplitMix64::seeded());
    assert_eq!(blast.raw, 5);
    assert_eq!(blast.center, [1244., 0., 0.]);
    assert!(!blast.reaches(Vec3::X * 219.));
    assert!(blast.reaches(Vec3::X * 220.));
    assert_eq!(Trap::damage(3, |n| n - 1), 65);
}

#[test]
#[ignore = "uses the installed MM6 object descriptors and campaign template"]
fn saved_blast_resumes_and_hits_only_once() {
    use std::time::Duration;
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut save = ActiveSave::new_campaign(&assets).unwrap();
    let mut blast = Blast::new(Vec3::ZERO, Vec3::X * 128., 0, &mut SplitMix64::seeded());
    blast.trap = Trap::Fire;
    blast.raw = 80;
    blast.visible = true;
    blast.age = 0.5;
    let restored: Blast = ron::from_str(&ron::to_string(&blast).unwrap()).unwrap();
    assert!(!restored.visible);
    save.trigger_trap(restored, 2);
    let mut party = Party::default();
    for m in &mut party.members {
        m.hp = 500;
        m.conditions = 0;
    }
    let mut app = App::new();
    app.insert_resource(save)
        .insert_resource(assets)
        .insert_resource(party)
        .add_message::<Reaction>()
        .init_resource::<Time>()
        .add_systems(Update, advance);
    app.world_mut().spawn((Player, Transform::default()));
    app.world_mut()
        .resource_mut::<Time>()
        .advance_by(Duration::from_millis(125));
    let hp = |app: &App| app.world().resource::<Party>().members.each_ref().map(|m| m.hp);
    app.update();
    assert_eq!(hp(&app), [500; 4]);
    assert!(app.world().resource::<ActiveSave>().blasts()[0].visible);
    app.update();
    let after = hp(&app);
    assert!(after.iter().all(|v| (420..500).contains(v)));
    assert!(app.world().resource::<ActiveSave>().blasts().is_empty());
    app.update();
    assert_eq!(hp(&app), after);
    app.world_mut().resource_mut::<Party>().active = 1;
    let warnings = |app: &App| {
        app.world()
            .resource::<Messages<Reaction>>()
            .iter_current_update_messages()
            .filter(|r| matches!(r.kind, Kind::Animation(5)))
            .map(|r| r.member)
            .collect::<Vec<_>>()
    };
    for _ in 3..15 {
        app.update();
        assert!(warnings(&app).is_empty());
    }
    app.update();
    assert_eq!(warnings(&app), [2]);
    app.update();
    assert!(warnings(&app).is_empty());
}
