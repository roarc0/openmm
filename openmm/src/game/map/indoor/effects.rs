//! Map-local EVT changes. Reapply on entry and after a script mutates the map.
use crate::{assets::GameAssets, game::state::WorldState, prepare::loading::PreparedIndoorWorld};
use bevy::prelude::*;
use openmm_data::{enums::FaceAttributes, evt::GameEvent};
use std::collections::HashMap;

#[derive(Component)]
pub(super) struct StaticLight(pub usize);
#[derive(Component)]
pub(super) struct Facet(pub usize);

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
pub(crate) struct Changes {
    lights: HashMap<usize, bool>,
    textures: HashMap<usize, String>,
    masks: HashMap<usize, (u32, u32)>,
    outdoor: HashMap<(i32, i32), (u32, u32)>,
}

fn change(bits: &mut (u32, u32), mask: u32, on: u8) {
    bits.0 |= mask;
    if on != 0 {
        bits.1 |= mask;
    } else {
        bits.1 &= !mask;
    }
}
impl Changes {
    pub(crate) fn record(&mut self, event: &GameEvent) {
        match event {
            GameEvent::ToggleIndoorLight { light_id, on } if *light_id >= 0 => {
                self.lights.insert(*light_id as usize, *on != 0);
            }
            GameEvent::SetTexture { face_id, texture_name } if *face_id >= 0 => {
                self.textures.insert(*face_id as usize, texture_name.clone());
            }
            GameEvent::SetFacesBit { face_id, bit, on } if *face_id >= 0 => {
                change(self.masks.entry(*face_id as usize).or_default(), *bit as u32, *on)
            }
            GameEvent::SetFacetBitOutdoors { model, facet, mask, on } => {
                change(self.outdoor.entry((*model, *facet)).or_default(), *mask, *on)
            }
            _ => {}
        }
    }
    fn blocks(&self, face: Option<usize>) -> bool {
        !face
            .and_then(|id| self.masks.get(&id))
            .is_some_and(|&(_, set)| set & FaceAttributes::DONT_BLOCK.bits() != 0)
    }
}

#[derive(Resource)]
pub(crate) struct Refresh;

pub(super) fn refresh(mut commands: Commands) {
    commands.insert_resource(Refresh);
}

pub(super) fn apply(
    mut commands: Commands,
    world: Res<WorldState>,
    mut lights: Query<(&StaticLight, &mut Visibility)>,
    mut faces: Query<(&Facet, &mut MeshMaterial3d<StandardMaterial>)>,
    mut outdoor: Query<(&super::super::outdoor::BspSubMesh, &mut Visibility), Without<StaticLight>>,
    prepared: Option<Res<PreparedIndoorWorld>>,
    game: Res<GameAssets>,
    cfg: Res<crate::system::config::GameConfig>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut cache: Local<HashMap<String, Handle<StandardMaterial>>>,
) {
    commands.remove_resource::<Refresh>();
    let Some(state) = world.game_vars.map_effects.get(&world.map.name.to_string()) else {
        return;
    };
    if world.map.name.is_outdoor() {
        for (mesh, mut vis) in &mut outdoor {
            let model = mesh.model_index as i32;
            let bits = state.outdoor.get(&(model, -1)).or_else(|| {
                mesh.face_indices
                    .first()
                    .and_then(|id| state.outdoor.get(&(model, *id as i32)))
            });
            if let Some(&(mask, on)) = bits
                && mask & FaceAttributes::INVISIBLE.bits() != 0
            {
                *vis = if on & FaceAttributes::INVISIBLE.bits() != 0 {
                    Visibility::Hidden
                } else {
                    Visibility::Inherited
                };
            }
        }
        return;
    }
    for (light, mut vis) in &mut lights {
        if let Some(&on) = state.lights.get(&light.0) {
            *vis = if on { Visibility::Inherited } else { Visibility::Hidden };
        }
    }
    for (face, mut material) in &mut faces {
        let Some(name) = state.textures.get(&face.0) else {
            continue;
        };
        if let Some(handle) = cache.get(name) {
            material.0 = handle.clone();
            continue;
        }
        let Some(img) = game.lod().bitmap(name) else {
            warn!("Missing EVT bitmap {name}");
            continue;
        };
        let mut image = crate::assets::dynamic_to_bevy_image(img);
        image.sampler = crate::assets::sampler_for_filtering(&cfg.models_filtering);
        let mut mat = crate::prepare::loading::indoor_material(name);
        mat.base_color_texture = Some(images.add(image));
        material.0 = materials.add(mat);
        cache.insert(name.clone(), material.0.clone());
    }
    if let Some(p) = prepared
        && state
            .masks
            .values()
            .any(|&(mask, _)| mask & FaceAttributes::DONT_BLOCK.bits() != 0)
    {
        commands.insert_resource(super::super::collision::build_indoor_colliders(
            p.collision_walls
                .iter()
                .filter(|w| state.blocks(w.blv_face))
                .cloned()
                .collect(),
            p.collision_floors
                .iter()
                .filter(|w| state.blocks(w.blv_face))
                .cloned()
                .collect(),
            p.collision_ceilings
                .iter()
                .filter(|w| state.blocks(w.blv_face))
                .cloned()
                .collect(),
        ));
    }
}

#[test]
fn map_changes_roundtrip_without_crossing_map_boundaries() {
    use crate::game::state::state::GameVariables;
    let mut vars = GameVariables::default();
    let state = vars.map_effects.entry("cd2".into()).or_default();
    for on in [1, 0, 1] {
        state.record(&GameEvent::SetFacesBit {
            face_id: 4522,
            bit: FaceAttributes::DONT_BLOCK.bits() as i32,
            on,
        });
        assert_eq!(state.blocks(Some(4522)), on == 0);
    }
    state.record(&GameEvent::SetTexture {
        face_id: 4298,
        texture_name: "lavatyl".into(),
    });
    state.record(&GameEvent::ToggleIndoorLight { light_id: 48, on: 0 });
    let vars: GameVariables = ron::from_str(&ron::to_string(&vars).unwrap()).unwrap();
    let state = &vars.map_effects["cd2"];
    assert_eq!(state.textures[&4298], "lavatyl");
    assert!(!state.lights[&48]);
    assert!(state.blocks(Some(4523)));
    assert!(!vars.map_effects.contains_key("oracle"));
}

#[test]
#[ignore = "uses the installed MM6 maps"]
fn mutable_faces_are_isolated_and_oracle_lights_resolve() {
    use openmm_data::{Assets, EvtFile, blv::Blv};
    let assets = Assets::new(openmm_data::get_data_path()).unwrap();
    let map = Blv::load(&assets, "cd2.blv").unwrap();
    let meshes = map.scripted_meshes(&Default::default(), &Default::default(), &[4298].into());
    assert!(meshes.iter().any(|mesh| mesh.face_indices == [4298]));
    assert!(meshes.iter().any(|mesh| mesh.face_indices.len() > 1));
    let map = Blv::load(&assets, "oracle.blv").unwrap();
    let evt = EvtFile::parse(&assets, "oracle").unwrap();
    let mut changes = Changes::default();
    for step in &evt.events[&2] {
        changes.record(&step.event);
    }
    assert!(changes.lights.contains_key(&48));
    assert!(map.lights[48].radius > 0);
    for id in changes.lights.keys() {
        assert!(*id < map.lights.len());
    }
}
