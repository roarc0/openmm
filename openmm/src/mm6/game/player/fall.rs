//! Falling is tracked per player, so loading a new map cannot carry a previous peak.
use super::{Player, PlayerPhysics, PlayerSettings, air::AirMagic, party::Party};
use crate::mm6::game::{
    actors::damage::wound,
    events::reactions::{Kind, Reaction},
    save::ActiveSave,
    state::{GameTime, WorldState},
};
use bevy::prelude::*;

#[derive(Component, Default)]
pub(super) struct Descent {
    peak: Option<f32>,
    warned: bool,
}

#[derive(Debug, PartialEq)]
enum Event {
    Fast,
    Land(f32),
}

impl Descent {
    fn step(&mut self, height: f32, speed: f32, grounded: bool, protected: bool) -> Option<Event> {
        if protected || speed > 0. {
            self.peak = Some(height);
            self.warned = false;
            return None;
        }
        let peak = self.peak.get_or_insert(height);
        *peak = peak.max(height);
        if grounded {
            let drop = *peak - height;
            *peak = height;
            self.warned = false;
            return (drop > 512.).then_some(Event::Land(drop));
        }
        // 4646B4 (indoor) and 46601A (outdoor) compare strictly below -500.
        if speed < -500. && !self.warned {
            self.warned = true;
            return Some(Event::Fast);
        }
        None
    }
}

// 47FEE0 receives trunc(maximum HP * 0.1) times the drop, divided by 256.
fn injury(max_hp: i16, drop: f32) -> i16 {
    (f32::from(max_hp.max(0) / 10) * drop / 256.) as i16
}

pub(super) fn react(
    mut players: Query<(&Transform, &PlayerPhysics, &mut Descent), With<Player>>,
    (settings, state, air): (Res<PlayerSettings>, Res<WorldState>, Res<AirMagic>),
    clock: Res<GameTime>,
    mut party: ResMut<Party>,
    mut save: ResMut<ActiveSave>,
    mut reactions: MessageWriter<Reaction>,
) {
    let Ok((tf, physics, mut descent)) = players.single_mut() else {
        return;
    };
    // Native gravity is 5 per 128 Hz tick. Compare speeds at equal fall distance.
    let speed = physics.vertical_velocity * (640. / settings.gravity).sqrt();
    let protected = state.player.fly_mode || air.feather || air.leap != Vec3::ZERO;
    match descent.step(tf.translation.y, speed, physics.on_ground, protected) {
        Some(Event::Fast) => {
            let kind = if state.map.name.is_outdoor() {
                Kind::Animation(66)
            } else {
                Kind::Expression(46)
            };
            for member in 0..4 {
                reactions.write(Reaction { member, kind });
            }
        }
        Some(Event::Land(drop)) => {
            for i in 0..4 {
                let amount = injury(party.members[i].max_hp, drop);
                if amount > 0 && party.members[i].hp > 0 {
                    reactions.write(wound(&mut party, &mut save, i, amount, clock.total_minutes()));
                }
            }
        }
        None => {}
    }
}

#[test]
fn descent_warns_once_and_only_long_unprotected_landings_hurt() {
    let mut d = Descent::default();
    assert_eq!(d.step(800., 0., true, false), None);
    assert_eq!(d.step(600., -500., false, false), None);
    assert_eq!(d.step(590., -501., false, false), Some(Event::Fast));
    assert_eq!(d.step(400., -600., false, false), None);
    assert_eq!(d.step(288., 0., true, false), None);
    assert_eq!(d.step(900., 0., true, false), None);
    assert_eq!(d.step(600., -700., false, false), Some(Event::Fast));
    assert_eq!(d.step(100., 0., true, false), Some(Event::Land(800.)));
    assert_eq!(injury(39, 800.), 9);
    assert_eq!(d.step(100., 0., true, false), None);
    d.step(900., 0., true, false);
    assert_eq!(d.step(220., -900., false, true), None);
    assert_eq!(d.step(100., 0., true, false), None);
}

#[test]
#[ignore = "uses the installed portrait and audio tables"]
fn a_long_fall_plays_the_hurt_voice_only_on_landing() {
    use crate::mm6::{
        assets::GameAssets,
        game::{
            events::reactions,
            sound::{SoundManager, effects::PlayUiSoundEvent},
        },
    };
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let save = ActiveSave::new_campaign(&assets).unwrap();
    let mut state = WorldState::default();
    state.map.name = save.map_name.clone();
    let mut party = Party::default();
    for m in &mut party.members {
        m.max_hp = 40;
        m.hp = 40;
    }
    let mut app = App::new();
    app.insert_resource(SoundManager::from_game_assets(&assets).unwrap())
        .insert_resource(assets)
        .insert_resource(save)
        .insert_resource(party)
        .insert_resource(state)
        .init_resource::<Time>()
        .init_resource::<GameTime>()
        .init_resource::<PlayerSettings>()
        .init_resource::<AirMagic>()
        .add_message::<Reaction>()
        .add_message::<PlayUiSoundEvent>()
        .add_systems(Update, (react, reactions::update).chain());
    let id = app
        .world_mut()
        .spawn((Player, Transform::from_xyz(0., 900., 0.), PlayerPhysics::default()))
        .id();
    app.update();
    app.world_mut().entity_mut(id).insert((
        Transform::from_xyz(0., 600., 0.),
        PlayerPhysics {
            vertical_velocity: -2300.,
            on_ground: false,
        },
    ));
    app.update();
    assert_eq!(app.world().resource::<Party>().members[0].expression.index(), 5);
    assert!(app.world().resource::<Messages<PlayUiSoundEvent>>().is_empty());
    app.world_mut().entity_mut(id).insert((
        Transform::from_xyz(0., 100., 0.),
        PlayerPhysics {
            vertical_velocity: 0.,
            on_ground: true,
        },
    ));
    app.update();
    assert_eq!(app.world().resource::<Party>().members[0].hp, 28);
    assert_eq!(app.world().resource::<ActiveSave>().party.characters[0].hp, 28);
    assert_eq!(app.world().resource::<Messages<PlayUiSoundEvent>>().len(), 4);
}
