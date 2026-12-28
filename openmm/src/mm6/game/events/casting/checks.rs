use super::*;
use crate::mm6::game::{sound::effects::test_hud, state::WorldState};

#[test]
#[ignore = "installed MM6 Create Food book and feedback sounds"]
fn surplus_food_spends_mana_and_recovery_with_failure_feedback() {
    let mut app = learned_spell(19, 377, 78, 40);
    app.init_resource::<WorldState>().insert_resource(test_hud());
    let w = app.world_mut();
    w.resource_mut::<WorldState>().game_vars.food = 8;
    w.resource_mut::<ActiveSave>().party.food = 8;
    assert!(w.resource_mut::<GameTime>().set_clock("11:59"));
    w.write_message(Command::Begin { caster: 0, id: 78 });
    app.update();
    let w = app.world_mut();
    let p = &w.resource::<ActiveSave>().party;
    assert_eq!(
        (p.food, p.characters[0].sp, p.characters[0].recovery_delay),
        (8, 20, 206)
    );
    assert_eq!(w.resource::<WorldState>().game_vars.food, 8);
    assert_eq!(w.resource::<Party>().members[0].sp, 20);
    assert_eq!(
        w.resource_mut::<Messages<PlayUiSoundEvent>>()
            .drain()
            .map(|s| s.sound_id)
            .collect::<Vec<_>>(),
        [209]
    );
    assert!(matches!(
        w.resource_mut::<Messages<Reaction>>().drain().next().unwrap().kind,
        Kind::Animation(FAILURE_REACTION)
    ));
}

#[test]
#[ignore = "installed MM6 Divine Intervention book and character growth"]
fn intervention_restores_healthy_maxima_and_daily_casts_reset_at_three() {
    use crate::mm6::game::events::reactions::PortraitEffect;
    let mut app = learned_spell(19, 387, 88, 100);
    app.add_message::<PortraitEffect>();
    let w = app.world_mut();
    assert!(w.resource_mut::<GameTime>().set_clock("20:59"));
    let c = &mut w.resource_mut::<ActiveSave>().party.characters[0];
    c.class = 15;
    c.level = 8;
    c.base_stats = [20; 7];
    c.birth_year = 1140;
    assert!(c.use_armageddon(1));
    let m = &mut w.resource_mut::<Party>().members[1];
    m.max_hp = 1;
    m.max_sp = 0;
    m.hp = 0;
    m.sp = 0;
    m.conditions = 1 << 14;
    w.write_message(Command::Begin { caster: 0, id: 88 });
    app.update();
    let w = app.world_mut();
    assert_eq!(
        w.resource_mut::<Messages<PortraitEffect>>()
            .drain()
            .map(|e| e.member)
            .collect::<Vec<_>>(),
        [0, 1, 2, 3]
    );
    let now = w.resource::<GameTime>().total_minutes();
    let saved = &w.resource::<ActiveSave>().party;
    let growth = w.resource::<GameAssets>().data().growth.as_ref().unwrap();
    for (m, c) in w.resource::<Party>().members.iter().zip(&saved.characters) {
        let maxima = growth.live_maxima(c, 0, now).unwrap();
        assert_eq!((m.max_hp, m.max_sp), maxima);
        assert_eq!((m.hp, m.sp), maxima);
        assert_eq!((c.hp, c.sp), (i32::from(m.hp), i32::from(m.sp)));
        assert_eq!((m.conditions, c.condition_mask()), (0, 0));
    }
    for (minutes, available) in [(181, false), (179, false), (1, true)] {
        app.world_mut().resource_mut::<GameTime>().advance_minutes(minutes);
        app.update();
        let c = &mut app.world_mut().resource_mut::<ActiveSave>().party.characters[0];
        assert_eq!(c.use_intervention(1), available);
        assert_eq!(c.use_armageddon(1), available);
    }
}

#[test]
#[ignore = "installed MM6 Moon Ray spellbook"]
fn moon_ray_rolls_once_for_visible_monsters_and_healing() {
    use crate::mm6::game::{
        actors::{ActorParams, MonsterAiType},
        map::collision::TerrainHeightMap,
        player::{Player, PlayerCamera},
    };
    use openmm_data::odm::ODM_SIZE;
    let mut app = learned_spell(20, 395, 96, 300);
    let w = app.world_mut();
    let eye = Vec3::new(0., 192., 512.);
    w.spawn((Player, Transform::from_translation(eye)));
    w.spawn((PlayerCamera, Camera::default(), GlobalTransform::from_translation(eye)));
    let mut heights = vec![0; ODM_SIZE * ODM_SIZE];
    heights[64 * ODM_SIZE + 64] = 8;
    w.insert_resource(TerrainHeightMap { heights });
    assert!(w.resource_mut::<GameTime>().set_clock("23:45"));
    w.resource_mut::<Party>().members[0].max_hp = 100;
    // Two visible, one behind the camera and one behind a hill in the same sight line.
    let targets = [-100., -200., 100., -1024., -4500.].map(|z| {
        let position = eye + Vec3::Z * z;
        let actor = Actor::new(ActorParams {
            name: "Test".into(),
            hp: 100,
            move_speed: 0.,
            position,
            hostile: true,
            sound_ids: [0; 4],
            tether_distance: 0.,
            attack_range: 1.,
            ddm_id: -1,
            group_id: 0,
            aggro_range: 0.,
            recovery_secs: 0.,
            sprite_half_height: 80.,
            collision_radius: 30.,
            can_fly: false,
            ai_type: MonsterAiType::Normal,
        });
        w.spawn((actor, GlobalTransform::from_translation(position))).id()
    });
    w.write_message(Command::Begin { caster: 0, id: 96 });
    app.update();
    let w = app.world();
    let amount = w.resource::<Party>().members[0].hp - 10;
    assert!((3..=12).contains(&amount));
    assert_eq!(
        targets.map(|id| 100 - w.get::<Actor>(id).unwrap().hp),
        [amount, amount, 0, 0, 0]
    );
}
