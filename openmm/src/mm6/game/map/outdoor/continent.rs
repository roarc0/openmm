//! Resident outdoor scenes. The active map owns the normal gameplay resources.
//! Parked scenes keep their terrain and buildings, but no live gameplay queries.
use super::{OdmName, PLAY_WIDTH, lazy_spawn, spawn};
use crate::mm6::{
    assets::GameAssets,
    game::{
        actors::projectile::{DropItem, Flight},
        events::{MapEvents, scripting},
        interaction::{DecorationInfo, clickable::Faces},
        map::{
            CurrentMap,
            collision::{BuildingColliders, TerrainHeightMap, WaterMap},
            indoor::{OccluderFaces, effects},
        },
        player::Player,
        save::{ActiveSave, actors::snapshot_outgoing},
        sound::music::PlayMusicEvent,
        sprites::{WorldEntity, shadows::CastSpriteShadow},
        state::{GameTime, WorldState},
    },
    prepare::loading::{LoadRequest, PreparedWorld},
    system::config::GameConfig,
};
use crate::shared::model_textures::ModelTextures;
use bevy::{
    ecs::{entity_disabling::Disabled, system::RunSystemOnce},
    prelude::*,
};
use openmm_data::utils::MapName;
use std::collections::BTreeMap;

#[derive(Resource)]
pub(super) struct Staging {
    pub(super) background: bool,
}

pub(crate) struct PartialScene {
    scene: Scene,
    key: OdmName,
    pending: lazy_spawn::PendingSpawns,
    progress: lazy_spawn::SpawnProgress,
}

#[derive(Resource)]
pub(crate) struct Root(pub Entity);

#[derive(Resource, Default)]
pub(crate) struct Continent(BTreeMap<OdmName, Scene>);

struct Scene {
    root: Root,
    prepared: PreparedWorld,
    ground: TerrainHeightMap,
    buildings: BuildingColliders,
    water: WaterMap,
    faces: Faces,
    occluders: OccluderFaces,
    textures: ModelTextures,
    events: MapEvents,
    sprites: Vec<(Entity, Option<Mesh3d>)>,
}

fn position(world: &mut World, root: Entity, map: &OdmName, center: &OdmName) {
    let x = map.x as i32 - center.x as i32;
    let z = map.y as i32 - center.y as i32;
    world.get_mut::<Transform>(root).unwrap().translation = Vec3::new(x as f32, 0., z as f32) * PLAY_WIDTH;
    *world.get_mut::<Visibility>(root).unwrap() = if x.abs().max(z.abs()) <= 1 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
}

/// Keep trees and other scenery visible without adding dormant triggers,
/// collision, lights or monster slots to the active ECS queries.
#[derive(Component)]
pub(crate) struct Scenery(pub(crate) Entity);

/// Immutable local placement under the translated map root. Only yaw changes.
#[derive(Component)]
pub(crate) struct SceneryCopy;

pub(super) fn prepare_scenery(world: &mut World) {
    use crate::mm6::game::sprites::{Billboard, material::SpriteMaterial};
    let root = world.resource::<Root>().0;
    let group = if let Some(&Scenery(group)) = world.get::<Scenery>(root) {
        if !world.contains_resource::<Staging>() {
            return;
        }
        group
    } else {
        let group = world
            .spawn((ChildOf(root), Transform::default(), Visibility::Hidden))
            .id();
        world.entity_mut(root).insert(Scenery(group));
        group
    };
    let objects: Vec<_> = world
        .query::<(
            &ChildOf,
            &DecorationInfo,
            &Transform,
            &Mesh3d,
            &MeshMaterial3d<SpriteMaterial>,
            Has<CastSpriteShadow>,
        )>()
        .iter(world)
        .filter(|(parent, info, ..)| parent.parent() == root && !info.hidden)
        .map(|(_, _, tf, mesh, material, cast_shadow)| {
            let copy = (
                ChildOf(group),
                *tf,
                mesh.clone(),
                material.clone(),
                Billboard,
                SceneryCopy,
                bevy::light::NotShadowReceiver,
                bevy::light::NotShadowCaster,
            );
            (copy, cast_shadow)
        })
        .collect();
    // Keep the source decoration's `billboard_shadows` choice.
    for (object, cast_shadow) in objects {
        let mut copy = world.spawn(object);
        if cast_shadow {
            copy.insert(CastSpriteShadow);
        }
    }
}

fn show_scenery(world: &mut World, visible: bool) {
    let root = world.resource::<Root>().0;
    if let Some(&Scenery(group)) = world.get::<Scenery>(root) {
        *world.get_mut::<Visibility>(group).unwrap() = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
}

impl Scene {
    fn park(world: &mut World) -> Self {
        show_scenery(world, true);
        let root = world.resource::<Root>().0;
        let mut sprites: Vec<_> = world
            .query_filtered::<(Entity, &ChildOf), With<WorldEntity>>()
            .iter(world)
            .filter_map(|(id, parent)| (parent.parent() == root).then_some(id))
            .collect();
        let lights: Vec<_> = sprites
            .iter()
            .filter_map(|&id| world.get::<Children>(id))
            .flat_map(|children| children.iter())
            .collect();
        sprites.extend(lights);
        // Disabled stops normal queries, including render extraction. Remove
        // the mesh explicitly so a previously visible instance cannot linger
        // at its old coordinates while the terrain root moves underneath it.
        let sprites = sprites
            .into_iter()
            .map(|id| {
                let mut entity = world.entity_mut(id);
                let mesh = entity.take::<Mesh3d>();
                entity.insert(Disabled);
                (id, mesh)
            })
            .collect();
        Self {
            sprites,
            root: world.remove_resource().unwrap(),
            prepared: world.remove_resource().unwrap(),
            ground: world.remove_resource().unwrap(),
            buildings: world.remove_resource().unwrap(),
            water: world.remove_resource().unwrap(),
            faces: world.remove_resource().unwrap(),
            occluders: world.remove_resource().unwrap_or_default(),
            textures: world.remove_resource().unwrap(),
            events: world.remove_resource().unwrap(),
        }
    }

    fn activate(mut self, world: &mut World) {
        for (id, mesh) in std::mem::take(&mut self.sprites) {
            if let Ok(mut e) = world.get_entity_mut(id) {
                e.remove::<Disabled>();
                if let Some(mesh) = mesh {
                    e.insert(mesh);
                }
                if e.contains::<DecorationInfo>() {
                    e.insert(scripting::decorations::Refresh);
                }
            }
        }
        self.restore(world);
        show_scenery(world, false);
        world.insert_resource(effects::Refresh);
    }

    fn restore(self, world: &mut World) {
        world.insert_resource(self.root);
        world.insert_resource(self.prepared);
        world.insert_resource(self.ground);
        world.insert_resource(self.buildings);
        world.insert_resource(self.water);
        world.insert_resource(self.faces);
        world.insert_resource(self.occluders);
        world.insert_resource(self.textures);
        world.insert_resource(self.events);
    }
}

// Removing and reinserting resources normally signals a map change. Preserve
// the active ticks too, so background batches cannot re-trigger EVT skins.
fn suspend<R: Resource<Mutability = bevy::ecs::component::Mutable>>(
    world: &mut World,
) -> impl FnOnce(&mut World) + use<R> {
    let ticks = world.get_resource_ref::<R>().map(|r| (r.added(), r.last_changed()));
    let value = world.remove_resource::<R>();
    move |world| {
        if let (Some(value), Some((added, changed))) = (value, ticks) {
            world.insert_resource(value);
            let mut r = world.resource_mut::<R>();
            r.set_last_added(added);
            r.set_last_changed(changed);
        }
    }
}

impl Continent {
    pub(super) fn contains(&self, key: &OdmName) -> bool {
        self.0.contains_key(key)
    }

    pub(crate) fn stage(world: &mut World, key: OdmName, install: impl FnOnce(&mut Commands)) -> Option<PartialScene> {
        Self::batch(world, key, Vec::new(), |world| {
            install(&mut world.commands());
            world.flush();
            world.run_system_once(spawn::spawn_world).unwrap();
        })
    }

    pub(crate) fn resume(world: &mut World, mut part: PartialScene) -> Option<PartialScene> {
        let sprites = std::mem::take(&mut part.scene.sprites);
        Self::batch(world, part.key, sprites, move |world| {
            part.scene.restore(world);
            world.insert_resource(part.progress);
            world.insert_resource(part.pending);
        })
    }

    // Only the incoming root's children are parked. Restore active resources
    // before leaving this exclusive system, including between spawn batches.
    fn batch(
        world: &mut World,
        key: OdmName,
        mut sprites: Vec<(Entity, Option<Mesh3d>)>,
        setup: impl FnOnce(&mut World),
    ) -> Option<PartialScene> {
        let background = world.contains_resource::<CurrentMap>();
        let restore_current_map = suspend::<CurrentMap>(world);
        let restore_map_events = suspend::<MapEvents>(world);
        let restore_root = suspend::<Root>(world);
        let restore_prepared_world = suspend::<PreparedWorld>(world);
        let restore_terrain_height_map = suspend::<TerrainHeightMap>(world);
        let restore_building_colliders = suspend::<BuildingColliders>(world);
        let restore_water_map = suspend::<WaterMap>(world);
        let restore_faces = suspend::<Faces>(world);
        let restore_occluder_faces = suspend::<OccluderFaces>(world);
        let restore_model_textures = suspend::<ModelTextures>(world);
        let restore_spawn_progress = suspend::<lazy_spawn::SpawnProgress>(world);
        world.insert_resource(Staging { background });
        setup(world);
        world.insert_resource(CurrentMap(MapName::Outdoor(key.clone())));
        if background {
            world.resource_mut::<lazy_spawn::PendingSpawns>().frames_elapsed = lazy_spawn::EAGER_SPAWN_FRAMES;
        }
        if background && !world.resource::<PreparedWorld>().models.is_empty() {
            world.run_system_once(super::bsp::resume_models).unwrap();
        } else {
            world.run_system_once(lazy_spawn::lazy_spawn).unwrap();
            prepare_scenery(world);
        }
        world.remove_resource::<CurrentMap>();
        let mut scene = Scene::park(world);
        sprites.append(&mut scene.sprites);
        scene.sprites = sprites;
        world.remove_resource::<Staging>();
        let done = world.remove_resource::<lazy_spawn::SpawnProgress>().unwrap();
        restore_current_map(world);
        restore_map_events(world);
        restore_root(world);
        restore_prepared_world(world);
        restore_terrain_height_map(world);
        restore_building_colliders(world);
        restore_water_map(world);
        restore_faces(world);
        restore_occluder_faces(world);
        restore_model_textures(world);
        restore_spawn_progress(world);
        if let Some(pending) = world.remove_resource::<lazy_spawn::PendingSpawns>() {
            *world.get_mut::<Visibility>(scene.root.0).unwrap() = Visibility::Hidden;
            return Some(PartialScene {
                scene,
                key,
                pending,
                progress: done,
            });
        }
        let MapName::Outdoor(center) = world.resource::<WorldState>().map.name.clone() else {
            unreachable!()
        };
        position(world, scene.root.0, &key, &center);
        info!("Outdoor staged {key}: {} sprites", scene.sprites.len());
        world.init_resource::<Self>();
        world.resource_mut::<Self>().0.insert(key, scene);
        None
    }

    pub(super) fn cross(world: &mut World, key: OdmName, next: Vec3, yaw: f32) {
        let start = std::time::Instant::now();
        let source = world.resource::<CurrentMap>().0.clone();
        let MapName::Outdoor(old) = &source else { return };
        let destination = MapName::Outdoor(key.clone());
        let Some(mut grid) = world.remove_resource::<Self>() else {
            return;
        };
        let scene = grid.0.remove(&key).unwrap();
        world.insert_resource(LoadRequest {
            map_name: destination.clone(),
            spawn_position: None,
            spawn_yaw: None,
        });
        world.run_system_once(snapshot_outgoing).unwrap();
        world.remove_resource::<LoadRequest>();
        scripting::leave_outdoor(world);

        // Summons and camps are reconstructed from the map's saved groups.
        let transient: Vec<_> = world
            .query_filtered::<Entity, Or<(With<Flight>, With<DropItem>, (With<WorldEntity>, Without<ChildOf>))>>()
            .iter(world)
            .collect();
        for id in transient {
            world.despawn(id);
        }
        grid.0.insert(old.clone(), Scene::park(world));
        for (map, parked) in &grid.0 {
            position(world, parked.root.0, map, &key);
        }
        position(world, scene.root.0, &key, &key);
        let count = scene.sprites.len();
        scene.activate(world);
        world.insert_resource(grid);

        let now = world.resource::<GameTime>().total_minutes();
        let info = world
            .resource::<GameAssets>()
            .data()
            .mapstats
            .get(&destination.filename())
            .map(|m| (m.name.clone(), m.respawn_days));
        let mut save = world.resource_mut::<ActiveSave>();
        save.spawn_position = next;
        save.spawn_yaw = yaw;
        save.update_map(&destination);
        let refill = info
            .as_ref()
            .is_some_and(|(_, days)| save.enter_encounter_map(&destination, now, *days, true));
        let mut ws = world.resource_mut::<WorldState>();
        let flying = ws.game_vars.flying;
        ws.game_vars.cross_map(&source, &destination);
        ws.game_vars.flying = flying;
        ws.map.name = destination.clone();
        ws.map.display_name = info.map(|(s, _)| s);
        ws.map.map_x = key.x;
        ws.map.map_y = key.y;
        ws.player.position = next;
        ws.player.yaw = yaw;
        world.insert_resource(CurrentMap(destination));
        world
            .query_filtered::<&mut Transform, With<Player>>()
            .single_mut(world)
            .unwrap()
            .translation = next;
        if refill {
            world.run_system_once(lazy_spawn::refill).unwrap();
        }
        scripting::enter_outdoor(world);
        world.write_message(PlayMusicEvent {
            track: world.resource::<PreparedWorld>().music_track,
            volume: world.resource::<GameConfig>().music_volume,
        });
        info!(
            "Outdoor handoff {source} -> {key}: {count} sprites in {:?}",
            start.elapsed()
        );
    }
}

#[test]
fn scenery_copies_keep_the_billboard_shadow_choice() {
    use crate::mm6::game::interaction::DecorationInfo;
    let mut world = World::new();
    let root = world.spawn_empty().id();
    world.insert_resource(Root(root));
    let decoration = |world: &mut World, declist_id| {
        world
            .spawn((
                ChildOf(root),
                DecorationInfo {
                    global_event: None,
                    hidden: false,
                    event_id: 0,
                    position: Vec3::ZERO,
                    billboard_index: 0,
                    declist_id,
                    half_w: 0.,
                    half_h: 0.,
                    mask: None,
                    display_name: None,
                },
                Transform::from_xyz(declist_id as f32, 0., 0.),
                Mesh3d::default(),
                MeshMaterial3d::<crate::mm6::game::sprites::material::SpriteMaterial>::default(),
            ))
            .id()
    };
    let tree = decoration(&mut world, 1);
    world.entity_mut(tree).insert(CastSpriteShadow);
    decoration(&mut world, 2);
    prepare_scenery(&mut world);
    let mut copies = world.query_filtered::<(&Transform, Has<CastSpriteShadow>), With<SceneryCopy>>();
    let mut found: Vec<_> = copies
        .iter(&world)
        .map(|(tf, casts)| (tf.translation.x as i32, casts))
        .collect();
    found.sort();
    assert_eq!(found, [(1, true), (2, false)]);
}
