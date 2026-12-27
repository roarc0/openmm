//! 0x42C71F..0x42C83B and 0x454BD0. A failed placement resumes normal rest.
use super::*;
use crate::mm6::game::{map::collision::sample_terrain_height, player::party::creation::SplitMix64};
use openmm_data::{assets::provider::monster::Ambush, save::party::defeat::ASLEEP};

impl Site<'_, '_> {
    pub(super) fn roll_camp(&self, assets: &GameAssets, world: &WorldState, clock: &GameTime) -> Option<Ambush> {
        let map = world.map.name.filename();
        let info = assets.data().mapstats.get(&map)?;
        let mut rng = SplitMix64::seeded();
        let pool = rest::encounter_pool(info, || rng.index(100) as u8)?;
        // 0x454C2C skips the three peaceful peasant families.
        if !self.enemies.iter().any(|(_, a, p)| {
            a.hp > 0
                && !a.effects.incapacitated(clock.ticks())
                && p.and_then(|p| p.0.faction).is_some_and(|f| !f.civilian())
        }) {
            return None;
        }
        let (tf, _) = self.player.single().ok()?;
        let feet = tf.translation - Vec3::Y * self.settings.eye_height;
        let walls = self.buildings.as_deref();
        let floor = |p: Vec3| walls?.floor_contact(p.x, p.z, feet.y, MAX_STEP_UP);
        let start = floor(feet);
        for _ in 0..100 {
            let min = if self.map.is_some() { 512 } else { 256 };
            let distance = (min + rng.index(min * 2)) as f32;
            let angle = rng.index(2048) as f32 * std::f32::consts::TAU / 2048.;
            let dir = Vec3::new(angle.cos(), 0., -angle.sin());
            let mut point = feet + dir * distance;
            if let Some(map) = &self.map {
                if self.water.as_ref().is_some_and(|w| w.is_water_at(point.x, point.z)) {
                    continue;
                }
                point.y = sample_terrain_height(&map.map.height_map, point.x, point.z);
            } else {
                let Some((height, _)) = floor(point) else { continue };
                if start.is_none()
                    || (height - feet.y).abs() > 1024.
                    || walls?.wall_hit(tf.translation, dir, distance) < distance
                {
                    continue;
                }
                point.y = height;
            }
            let camp = Ambush {
                pool,
                center: crate::mm6::game::save::bevy_to_mm6_position(point),
                seed: rng.next_u64() as u32,
            };
            let count = camp.resolve(&map, assets.assets()).ok()?.get_actors().len();
            if count > 0 {
                return openmm_data::provider::monster::pack_fits(self.occupied.iter().len(), count).then_some(camp);
            }
        }
        None
    }
}

pub(super) fn interrupt(
    camp: Ambush,
    party: &mut Party,
    save: &mut ActiveSave,
    clock: &mut GameTime,
    map: String,
    sounds: &mut crate::mm6::game::sound::effects::Feedback,
) {
    let mut rng = SplitMix64::seeded();
    let awake = rng.index(4);
    for (i, (member, c)) in party.members.iter_mut().zip(&mut save.party.characters).enumerate() {
        if i == awake {
            member.conditions &= !ASLEEP;
        } else {
            member.conditions |= ASLEEP;
        }
        c.sync_conditions(member.conditions, clock.total_minutes());
    }
    party.active = awake;
    clock.advance_minutes(60 + rng.index(6) as u32);
    save.add_camp(map, camp);
    sounds.play(crate::mm6::screens::FeedbackSound::RestAmbush);
}

#[test]
#[ignore = "uses the installed New Sorpigal encounter table and campaign"]
fn interrupted_camp_wakes_one_member_and_replays_its_group() {
    use crate::mm6::game::sound::{SoundManager, effects::PlayUiSoundEvent};
    use bevy::{audio::Decodable, ecs::system::SystemState};

    let mut app = rest_app();
    app.add_message::<PlayUiSoundEvent>();
    let assets = app.world().resource::<GameAssets>();
    let map = "oute3.odm";
    let info = assets.data().mapstats.get(map).unwrap();
    let roll = |a, b| {
        rest::encounter_pool(info, {
            let mut r = [a, b].into_iter();
            move || r.next().unwrap()
        })
    };
    assert_eq!(roll(10, 0), None);
    assert_eq!(roll(9, 49), Some(1));
    assert_eq!(roll(0, 50), Some(2));
    let msg = assets.data().text.get(Label::RestAmbush).unwrap();
    assert_eq!(msg, "Encounter!");
    let mut save = ActiveSave::new_campaign(assets).unwrap();
    let mut manager = SoundManager::from_game_assets(assets).unwrap();
    let mut party = Party::default();
    let mut time = GameTime::default();
    let before = time.total_minutes();
    let food = save.party.food;
    party.members[0].hp = 1;
    let camp = Ambush {
        pool: 1,
        center: [-13480, -20192, 0],
        seed: 224,
    };
    let world = app.world_mut();
    let mut state = SystemState::<crate::mm6::game::sound::effects::Feedback>::new(world);
    interrupt(
        camp,
        &mut party,
        &mut save,
        &mut time,
        map.into(),
        &mut state.get_mut(world).unwrap(),
    );
    // 0x42C831 plays encounter (0xE3) once, after advancing the clock.
    let ids: Vec<_> = world
        .resource_mut::<Messages<PlayUiSoundEvent>>()
        .drain()
        .map(|event| event.sound_id)
        .collect();
    assert_eq!(ids, [227]);
    let mut clips = Assets::<AudioSource>::default();
    let handle = manager.load_sound(ids[0], &mut clips).unwrap();
    assert!(clips.get(&handle).unwrap().decoder().any(|sample| sample.abs() > 0.001));
    let assets = world.resource::<GameAssets>();
    assert_eq!(save.party.food, food);
    assert_eq!(party.members[0].hp, 1);
    assert!((60..=65).contains(&(time.total_minutes() - before)));
    for (i, m) in party.members.iter().enumerate() {
        assert_eq!(i == party.active, m.conditions & ASLEEP == 0);
        assert_eq!(
            m.conditions & ASLEEP,
            save.party.characters[i].condition_mask() & ASLEEP
        );
    }
    let bytes = ron::to_string(save.camps(map)).unwrap();
    let groups: Vec<Ambush> = ron::from_str(&bytes).unwrap();
    let positions = |c: Ambush| {
        c.resolve(map, assets.assets())
            .unwrap()
            .get_actors()
            .iter()
            .map(|a| (a.position, a.hp, a.variant))
            .collect::<Vec<_>>()
    };
    assert!(!positions(camp).is_empty());
    assert_eq!(positions(groups[0]), positions(camp));
}
