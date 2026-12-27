//! Remote interaction uses exactly the local EVT entry point, including ChangeEvent overrides.
use crate::mm6::game::{
    events::{EventQueue, MapEvents},
    interaction::{
        DecorationInfo,
        clickable::{FaceInfo, Faces},
        facing_rotation,
        raycast::{billboard_hit_test, point_in_polygon, ray_plane_intersect},
    },
    map::indoor::OccluderFaces,
    player::PlayerCamera,
    sprites::loading::SpriteSheet,
    state::WorldState,
};
use bevy::{ecs::system::SystemParam, prelude::*};

#[test]
fn distant_switch_respects_line_of_sight() {
    let face = FaceInfo {
        event_id: 43,
        normal: Vec3::Z,
        plane_dist: -1200.,
        vertices: [(-50., -50.), (50., -50.), (50., 50.), (-50., 50.)]
            .map(|(x, y)| Vec3::new(x, y, -1200.))
            .to_vec(),
    };
    assert_eq!(intersect(&face, Vec3::ZERO, Vec3::NEG_Z, 1200.), Some(1200.));
    assert_eq!(intersect(&face, Vec3::ZERO, Vec3::NEG_Z, 1100.), None);
    assert_eq!(intersect(&face, Vec3::X * 90., Vec3::NEG_Z, 1300.), None);
}

fn intersect(face: &FaceInfo, origin: Vec3, dir: Vec3, limit: f32) -> Option<f32> {
    let t = ray_plane_intersect(origin, dir, face.normal, face.plane_dist)?;
    (t <= limit + 0.01 && point_in_polygon(origin + dir * t, &face.vertices, face.normal)).then_some(t)
}

#[derive(SystemParam)]
pub(crate) struct Reach<'w, 's> {
    commands: Commands<'w, 's>,
    drops: Query<
        'w,
        's,
        (
            Entity,
            &'static crate::mm6::game::actors::projectile::DropItem,
            &'static GlobalTransform,
        ),
    >,
    camera: Query<'w, 's, &'static GlobalTransform, With<PlayerCamera>>,
    buildings: Option<Res<'w, crate::mm6::game::map::collision::BuildingColliders>>,
    faces: Option<Res<'w, Faces>>,
    walls: Option<ResMut<'w, OccluderFaces>>,
    objects: Query<
        'w,
        's,
        (
            &'static DecorationInfo,
            &'static GlobalTransform,
            Option<&'static SpriteSheet>,
        ),
    >,
    map: Option<Res<'w, MapEvents>>,
    queue: Option<ResMut<'w, EventQueue>>,
    config: Res<'w, crate::system::config::GameConfig>,
}

pub(super) enum Target {
    Item,
    Switch,
}

impl Reach<'_, '_> {
    pub(super) fn activate(
        &mut self,
        world: &mut WorldState,
        save: &mut super::ActiveSave,
        party: &super::Party,
        assets: &super::GameAssets,
    ) -> Option<Target> {
        let cam = self.camera.single().ok()?;
        let origin = cam.translation();
        let dir = *cam.forward();
        let mut limit = self.config.draw_distance;
        if let Some(walls) = &mut self.walls {
            limit = limit.min(walls.min_hit_t_max(origin, dir, limit));
        }
        if let Some(buildings) = &self.buildings {
            limit = buildings.wall_hit(origin, dir, limit);
        }
        let mut selected = None;
        if let Some(faces) = &self.faces {
            for face in &faces.faces {
                if let Some(t) = intersect(face, origin, dir, limit) {
                    limit = t;
                    selected = Some((face.event_id, None, face.center()));
                }
            }
        }
        for (info, tf, sheet) in &self.objects {
            if info.hidden {
                continue;
            }
            let center = tf.translation();
            let (w, h, mask) = if let Some(sheet) = sheet {
                let Some(&(w, h)) = sheet.state_dimensions.get(sheet.current_state) else {
                    continue;
                };
                (w / 2., h / 2., sheet.current_mask.as_deref())
            } else {
                (info.half_w, info.half_h, info.mask.as_deref())
            };
            if w <= 0. || h <= 0. {
                continue;
            }
            if let Some(t) = billboard_hit_test(origin, dir, center, facing_rotation(origin, dir, center), w, h, mask)
                && t < limit
            {
                limit = t;
                selected = Some((
                    info.global_event.unwrap_or(info.event_id),
                    info.global_event.map(|_| info.billboard_index),
                    center,
                ));
            }
        }
        let mut pickup = None;
        for (entity, item, at) in &self.drops {
            if let Some(t) = item.hit_distance(origin, dir, at.translation(), limit) {
                pickup = Some((entity, item.item, item.slot));
                limit = t;
            }
        }
        if let Some((entity, item, slot)) = pickup {
            if !crate::mm6::game::events::scripting::progress::take_ground_item(save, world, party, assets, item, slot)
            {
                return None;
            }
            self.commands.entity(entity).despawn();
            return Some(Target::Item);
        }
        let map = self.map.as_ref()?;
        let (id, source, center) = selected?;
        let evt = if source.is_some() {
            map.global.as_ref()?
        } else {
            map.evt.as_ref()?
        };
        if id == 0 || evt.events.get(&id)?.is_empty() {
            return None;
        }
        self.queue.as_mut()?.push_interaction(id, source, evt, center);
        Some(Target::Switch)
    }
}

#[test]
#[ignore = "installed MM6 Telekinesis book and trapped Goblinwatch chest"]
fn telekinesis_keeps_the_chest_origin_for_trap_damage() {
    use super::{ActiveSave, Command, GameAssets, Party, handle, learned_spell};
    use crate::mm6::{
        GameState,
        game::{
            events::{chest, load_map_events, scripting::dispatch::process_events},
            map::outdoor::ApplyTextureOutdoors,
            player::Player,
        },
        screens::fonts::GameFonts,
    };
    use openmm_data::evt::GameEvent;
    for distance in [800., 1600.] {
        let mut app = learned_spell(17, 365, 66, 50);
        let map = openmm_data::utils::MapName::try_from("d01.blv").unwrap();
        let mut world = WorldState::default();
        world.map.name = map.clone();
        app.insert_resource(world)
            .init_resource::<EventQueue>()
            .init_resource::<crate::mm6::game::player::PlayerSettings>()
            .init_resource::<Assets<Image>>()
            .init_resource::<NextState<GameState>>()
            .add_message::<ApplyTextureOutdoors>()
            .add_systems(Update, (process_events, chest::blast::advance).chain().after(handle));
        let w = app.world_mut();
        w.resource_scope(|w, assets: Mut<GameAssets>| {
            w.insert_resource(GameFonts::load(&assets));
            load_map_events(&mut w.commands(), &assets, "d01");
            chest::toggle(1, 1, 1, &map, &mut w.resource_mut::<ActiveSave>(), &assets);
        });
        w.flush();
        let event_id = *w
            .resource::<MapEvents>()
            .evt
            .as_ref()
            .unwrap()
            .events
            .iter()
            .find(|(_, steps)| steps.iter().any(|s| matches!(s.event, GameEvent::OpenChest { id: 1 })))
            .unwrap()
            .0;
        w.insert_resource(Faces {
            faces: vec![FaceInfo {
                event_id,
                normal: Vec3::Z,
                plane_dist: -distance,
                vertices: [(-50., -50.), (50., -50.), (50., 50.), (-50., 50.)]
                    .map(|(x, y)| Vec3::new(x, y, -distance))
                    .to_vec(),
            }],
        });
        w.spawn((PlayerCamera, GlobalTransform::IDENTITY));
        w.spawn((Player, Transform::default()));
        for m in &mut w.resource_mut::<Party>().members {
            m.hp = 500;
            m.conditions = 0;
        }
        w.write_message(Command::Begin { caster: 0, id: 66 });
        app.update();
        let w = app.world_mut();
        assert_eq!(w.resource::<Party>().members[0].sp, 20);
        assert_eq!(w.resource::<ActiveSave>().blasts().len(), 1);
        assert_eq!(w.resource::<ActiveSave>().loaded_chest(&map, 1).unwrap().flags & 1, 0);
        w.resource_mut::<Time>().advance_by(std::time::Duration::from_secs(2));
        app.update();
        let w = app.world();
        assert!(w.resource::<ActiveSave>().blasts().is_empty());
        assert_eq!(
            w.resource::<Party>().members.iter().any(|m| m.hp < 500),
            distance == 800.
        );
    }
}
