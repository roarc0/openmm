use super::*;

#[test]
#[ignore = "uses installed MM6 item data"]
fn space_searches_below_crosshair_once_without_enter_or_click_side_effects() {
    use crate::mm6::game::{actors::projectile::DropItem, events::casting::learned_spell, state::WorldState};
    let mut app = learned_spell(12, 301, 2, 20);
    app.init_resource::<WorldState>()
        .init_resource::<EntitySpatialIndex>()
        .init_resource::<EventQueue>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .add_systems(Update, world_interact_system);
    use bevy::camera::CameraProjection;
    let mut camera = Camera::default();
    camera.computed.clip_from_view = PerspectiveProjection { fov: 1.5, ..default() }.get_clip_from_view();
    app.world_mut().spawn((PlayerCamera, camera, GlobalTransform::IDENTITY));
    let mut drop_at = |x, y, z| {
        app.world_mut()
            .spawn((
                DropItem {
                    slot: None,
                    item: 301,
                    radius: 8.,
                },
                GlobalTransform::from_translation(Vec3::new(x, y, z)),
            ))
            .id()
    };
    let hidden = drop_at(0., 40., -100.);
    let side = drop_at(60., 0., -100.);
    let near = drop_at(0., -60., -150.);
    let far = drop_at(0., -60., -240.);
    let distant = drop_at(0., 0., -600.);
    // The upper half is occluded. A center-only wall test would miss this.
    app.insert_resource(OccluderFaces::new(vec![
        crate::mm6::game::map::indoor::OccluderFaceInfo {
            normal: Vec3::Z,
            plane_dist: -50.,
            vertices: vec![
                Vec3::new(-40., 5., -50.),
                Vec3::new(40., 5., -50.),
                Vec3::new(40., 60., -50.),
                Vec3::new(-40., 60., -50.),
            ],
        },
    ]));
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Enter);
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(MouseButton::Left);
    app.update();
    assert!(app.world().get::<DropItem>(near).is_some());
    app.world_mut().resource_mut::<ButtonInput<MouseButton>>().reset_all();
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    keys.reset_all();
    keys.press(KeyCode::Space);
    app.update();
    assert!(app.world().get::<DropItem>(near).is_none());
    app.world_mut().resource_mut::<ButtonInput<KeyCode>>().clear();
    app.update();
    assert!(app.world().get::<DropItem>(far).is_some());
    let mut pad = Gamepad::default();
    pad.digital_mut().press(GamepadButton::West);
    app.world_mut().spawn(pad);
    app.update();
    assert!(app.world().get::<DropItem>(far).is_none());
    for entity in [hidden, side, distant] {
        assert!(app.world().get::<DropItem>(entity).is_some());
    }
}

#[test]
#[ignore = "uses the installed MM6 inventory and monster tables"]
fn space_searches_opaque_corpse_pixels_once() {
    check_body_search(None);
}

#[test]
#[ignore = "uses the installed MM6 inventory and monster tables"]
fn gamepad_searches_opaque_corpse_pixels_once() {
    check_body_search(Some(GamepadButton::West));
}

fn check_body_search(button: Option<GamepadButton>) {
    use crate::mm6::game::{
        actors::{Actor, ActorParams, MonsterAiMode, combat::ActorDead, damage::CombatProfile},
        events::casting::learned_spell,
        map::spatial_index::rebuild_and_cull,
        save::actors::Origin,
        sprites::WorldEntity,
        state::WorldState,
    };
    use bevy::camera::CameraProjection;
    let mut app = learned_spell(12, 301, 2, 20);
    app.init_resource::<WorldState>()
        .init_resource::<EntitySpatialIndex>()
        .init_resource::<EventQueue>()
        .init_resource::<ButtonInput<KeyCode>>()
        .init_resource::<ButtonInput<MouseButton>>()
        .add_systems(Update, (rebuild_and_cull, world_interact_system).chain());
    let mut camera = Camera::default();
    camera.computed.clip_from_view = PerspectiveProjection { fov: 1.5, ..default() }.get_clip_from_view();
    app.world_mut().spawn((PlayerCamera, camera, GlobalTransform::IDENTITY));
    let assets = app.world().resource::<crate::mm6::assets::GameAssets>();
    let stats = assets.data().monsters.get("Goblin", 1).unwrap();
    let entry =
        openmm_data::provider::monster::resolve_entry((stats.id - 1) as u8, assets.data(), assets.assets()).unwrap();
    let (states, masks, w, h) = crate::mm6::game::sprites::loading::load_entity_sprites(
        &entry.standing_sprite,
        &entry.walking_sprite,
        &entry.attacking_sprite,
        &entry.dying_sprite,
        stats.id,
        assets.assets(),
        &mut default(),
        &mut default(),
        &mut None,
        entry.variant,
        entry.palette_id,
        false,
    );
    let scale = assets.assets().lod().dsft_scale_for_group(&entry.standing_sprite);
    let (w, h) = (w * scale, h * scale);
    let last = masks[3].last().unwrap().clone();
    let mut sheet = SpriteSheet::new(states, vec![(w, h); masks.len()], masks);
    sheet.current_state = 3;
    sheet.current_mask = Some(last[0].clone());
    let position = Vec3::new(0., h * 0.5 - 160., -300.);
    // The old three probes missed all five facing masks on this frame.
    for mask in &last {
        assert!([0.25, 0.5, 0.75].into_iter().all(|v| !mask.test(0.5, v)));
        let hit = search_body(mask, position, Vec3::X * (w * 0.5), h * 0.5, |point| {
            let ray = point.normalize();
            billboard_hit_test(Vec3::ZERO, ray, position, Quat::IDENTITY, w * 0.5, h * 0.5, Some(mask))
        });
        assert!(hit.is_some());
    }
    let mut actor = Actor::new(ActorParams {
        name: "Goblin".into(),
        hp: 0,
        position,
        move_speed: 0.,
        hostile: true,
        sound_ids: [0; 4],
        tether_distance: 0.,
        attack_range: 0.,
        ddm_id: 0,
        group_id: 0,
        aggro_range: 0.,
        recovery_secs: 0.,
        sprite_half_height: h * 0.5,
        collision_radius: 32.,
        can_fly: false,
        ai_type: default(),
    });
    actor.pending_loot = Some((301, false));
    let body = app
        .world_mut()
        .spawn((
            WorldEntity,
            Visibility::default(),
            Transform::from_translation(position),
            GlobalTransform::from_translation(position),
            MonsterInteractable { name: "Goblin".into() },
            sheet,
            actor,
            MonsterAiMode::Wander,
            Origin::Placed(0),
            ActorDead,
            CombatProfile(entry.combat),
        ))
        .id();
    let pad = app.world_mut().spawn(Gamepad::default()).id();
    let press = |app: &mut App| {
        if let Some(button) = button {
            let mut pad = app.world_mut().get_mut::<Gamepad>(pad).unwrap();
            pad.digital_mut().reset_all();
            pad.digital_mut().press(button);
        } else {
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.reset_all();
            keys.press(KeyCode::Space);
        }
        app.update();
    };
    let count = |app: &App| app.world().resource::<WorldState>().game_vars.item_count(301);
    app.insert_resource(OccluderFaces::new(vec![
        crate::mm6::game::map::indoor::OccluderFaceInfo {
            normal: Vec3::Z,
            plane_dist: -100.,
            vertices: vec![
                Vec3::new(-200., -200., -100.),
                Vec3::new(200., -200., -100.),
                Vec3::new(200., 200., -100.),
                Vec3::new(-200., 200., -100.),
            ],
        },
    ]));
    press(&mut app);
    assert_eq!(count(&app), 0);
    app.world_mut().remove_resource::<OccluderFaces>();
    press(&mut app);
    assert_eq!(count(&app), 1);
    assert!(app.world().get::<Actor>(body).is_none());
    press(&mut app);
    assert_eq!(count(&app), 1);
}
