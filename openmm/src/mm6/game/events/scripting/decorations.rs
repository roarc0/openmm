//! Runtime decoration selectors and visual overrides, keyed by source slot, not spawn order.
use crate::mm6::game::{
    events::events::MapEvents,
    sprites::loading::{AlphaMask, sprite_to_material_with_mask},
};
use crate::mm6::{
    assets::GameAssets,
    game::{
        interaction::{DecorationInfo, DecorationTrigger},
        map::CurrentMap,
        player::party::creation::SplitMix64,
        spawn::{
            SpawnCtx,
            decoration::{DecSpriteCache, spawn_decoration},
        },
        sprites::{loading::SpriteCache, material::SpriteMaterial},
        state::WorldState,
    },
    prepare::loading::{PreparedIndoorWorld, PreparedWorld},
};
use bevy::{ecs::system::SystemParam, prelude::*};
use openmm_data::{evt::GameEvent, provider::decorations::DecorationEntry};
use std::{collections::HashMap, sync::Arc};

// Prepare static SetSprite alternatives before the player can interact. A
// replacement mesh spawned in PostUpdate misses the billboard facing pass.
struct Skin {
    material: Handle<SpriteMaterial>,
    mask: Arc<AlphaMask>,
}

#[derive(Default)]
pub(crate) struct Skins(HashMap<u16, Skin>);

impl Skins {
    fn prepare(
        &mut self,
        game: &GameAssets,
        evt: &openmm_data::EvtFile,
        images: &mut Assets<Image>,
        materials: &mut Assets<SpriteMaterial>,
    ) {
        let lod = game.lod();
        for step in evt.events.values().flatten() {
            let GameEvent::SetSprite { sprite_name, .. } = &step.event else {
                continue;
            };
            let Some((id, _)) = lod.billboard_item_by_name(sprite_name) else {
                continue;
            };
            if self.0.contains_key(&id) || lod.billboard_animation_frame_count(id) > 1 {
                continue;
            }
            if let Some(sprite) = lod.billboard(&sprite_name.to_ascii_lowercase(), id) {
                let (material, mask) = sprite_to_material_with_mask(sprite.image.to_rgba8(), images, materials, false);
                self.0.insert(id, Skin { material, mask });
            }
        }
    }

    fn change(
        &self,
        game: &GameAssets,
        source: &DecorationEntry,
        dest: &DecorationEntry,
        info: &mut DecorationInfo,
    ) -> Option<(Name, MeshMaterial3d<SpriteMaterial>)> {
        let plain = |d: &DecorationEntry| {
            !d.is_directional
                && d.num_frames <= 1
                && d.flicker_rate == 0.
                && d.light_radius == 0
                && d.sound_id == 0
                && !d.emit_fire
                && game.lod().billboard_luminous_light_radius(d.declist_id) == 0
        };
        if info.declist_id != source.declist_id
            || !plain(source)
            || !plain(dest)
            || source.no_block_movement != dest.no_block_movement
            || (source.width, source.height) != (dest.width, dest.height)
        {
            return None;
        }
        let skin = self.0.get(&dest.declist_id)?;
        info.mask = Some(skin.mask.clone());
        info.declist_id = dest.declist_id;
        info.display_name.clone_from(&dest.display_name);
        Some((
            Name::new(format!("decoration:{}", dest.sprite_name)),
            MeshMaterial3d(skin.material.clone()),
        ))
    }
}

#[derive(Default, Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Change {
    event: Option<u16>,
    hidden: Option<bool>,
    sprite: Option<String>,
}
impl Change {
    pub(super) fn redirect(&mut self, id: i32) {
        self.event = Some(if id == 0 {
            0
        } else {
            400 + u16::from(id.wrapping_sub(400) as u8)
        });
        if id == 0 {
            self.hidden = Some(true);
        }
    }
    pub(super) fn swap(&mut self, visibility: u8, name: &str) {
        self.hidden = Some(visibility == 0);
        if !name.is_empty() && name != "0" {
            self.sprite = Some(name.to_ascii_lowercase());
        }
    }
}
#[derive(Component)]
pub(crate) struct Hidden;
#[derive(Component)]
pub(crate) struct Refresh;

#[derive(SystemParam)]
pub(crate) struct DecorationMap<'w> {
    current: Res<'w, CurrentMap>,
    indoor: Option<Res<'w, PreparedIndoorWorld>>,
    outdoor: Option<Res<'w, PreparedWorld>>,
}

impl DecorationMap<'_> {
    fn entries(&self) -> Option<&openmm_data::assets::Decorations> {
        if self.current.0.is_indoor() {
            self.indoor.as_ref().map(|m| &m.decorations)
        } else {
            self.outdoor.as_ref().map(|m| &m.decorations)
        }
    }
}

pub(super) fn initialize(map: DecorationMap, game: Res<GameAssets>, mut world: ResMut<WorldState>) {
    let Some(entries) = map.entries() else { return };
    world
        .game_vars
        .decorations
        .entry(map.current.0.to_string())
        .or_insert_with(|| {
            let mut rng = SplitMix64::seeded();
            entries
                .iter()
                .filter(|d| d.event_id == 0)
                .filter_map(|d| {
                    let event = game.data().decoration_events.roll(d.declist_id, |n| rng.index(n))?;
                    Some((
                        d.billboard_index,
                        Change {
                            event: Some(event),
                            ..default()
                        },
                    ))
                })
                .take(124)
                .collect()
        });
}
pub(super) fn update(
    world: &mut WorldState,
    entities: &Query<(Entity, &DecorationInfo)>,
    commands: &mut Commands,
    index: usize,
    f: impl FnOnce(&mut Change),
) {
    let changes = world
        .game_vars
        .decorations
        .entry(world.map.name.to_string())
        .or_default();
    f(changes.entry(index).or_default());
    if let Some((entity, _)) = entities.iter().find(|(_, d)| d.billboard_index == index) {
        commands.entity(entity).insert(Refresh);
    }
}

#[derive(SystemParam)]
pub(crate) struct DecorationAssets<'w> {
    game: Res<'w, GameAssets>,
    images: ResMut<'w, Assets<Image>>,
    materials: ResMut<'w, Assets<SpriteMaterial>>,
    meshes: ResMut<'w, Assets<Mesh>>,
    cfg: Res<'w, crate::system::config::GameConfig>,
}

type ChangedDecorations<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut DecorationInfo,
        &'static mut Visibility,
        Option<&'static ChildOf>,
        Option<&'static DecorationTrigger>,
        Has<Refresh>,
    ),
    Or<(Added<DecorationInfo>, With<Refresh>)>,
>;

pub(crate) fn apply(
    mut commands: Commands,
    map: DecorationMap,
    world: Res<WorldState>,
    DecorationAssets {
        game,
        mut images,
        mut materials,
        mut meshes,
        cfg,
    }: DecorationAssets,
    events: Option<Res<MapEvents>>,
    mut skins: Local<Skins>,
    mut objects: ChangedDecorations,
) {
    if map.current.is_changed() || events.as_ref().is_some_and(|e| e.is_added()) {
        skins.0.clear();
        if let Some(evt) = events.as_ref().and_then(|e| e.evt.as_ref()) {
            skins.prepare(&game, evt, &mut images, &mut materials);
        }
    }
    let changes = world.game_vars.decorations.get(&map.current.0.to_string());
    let mut cache = DecSpriteCache::default();
    let mut sprite_cache = SpriteCache::default();
    let entries = map.entries();
    for (entity, mut info, mut visibility, parent, trigger, refresh) in &mut objects {
        if refresh {
            commands.entity(entity).remove::<Refresh>();
        }
        let change = changes.and_then(|m| m.get(&info.billboard_index));
        if let Some(c) = change {
            info.global_event = c.event;
            if let Some(hidden) = c.hidden {
                info.hidden = hidden;
            }
        }
        if info.hidden {
            commands.entity(entity).insert(Hidden);
            *visibility = Visibility::Hidden;
            continue;
        } else if refresh {
            commands.entity(entity).remove::<Hidden>();
            *visibility = Visibility::Inherited;
        }
        let Some(name) = change.and_then(|c| c.sprite.as_ref()) else {
            continue;
        };

        let Some((id, _)) = game.assets().lod().billboard_item_by_name(name) else {
            warn!("Unknown SetSprite decoration {name}");
            continue;
        };
        // A freshly spawned replacement also matches Added on the next frame.
        if info.declist_id == id {
            continue;
        }
        let Some(source) = entries.and_then(|r| r.iter().find(|d| d.billboard_index == info.billboard_index)) else {
            continue;
        };
        let Some(replacement) = source.replacement(game.assets(), name) else {
            warn!("Missing SetSprite decoration {name}");
            continue;
        };
        if let Some(bundle) = skins.change(&game, source, &replacement, &mut info) {
            commands.entity(entity).insert(bundle);
            continue;
        }
        let [x, y, z] = source.position;
        let pos = crate::mm6::game::map::coords::mm6_position_to_bevy(x, y, z).into();
        let mut ctx = SpawnCtx {
            actors: None,
            game_assets: &game,
            images: &mut images,
            meshes: &mut meshes,
            sprite_materials: &mut materials,
            sprite_cache: &mut sprite_cache,
            billboard_shadows: cfg.billboard_shadows,
            actor_shadows: cfg.actor_shadows,
        };
        if let Some(new) = spawn_decoration(
            &mut commands,
            &mut ctx,
            &replacement,
            pos,
            parent.map(ChildOf::parent),
            &mut cache,
        ) {
            // Carry the current selector and proximity edge across the entity swap.
            if let Some(t) = trigger {
                commands.entity(new).insert(*t);
            }
            let global_event = info.global_event;
            commands.entity(new).queue(move |mut child: EntityWorldMut| {
                if let Some(mut i) = child.get_mut::<DecorationInfo>() {
                    i.global_event = global_event;
                }
            });
            commands.entity(entity).try_despawn();
        }
    }
}
#[test]
fn visibility_only_preserves_sprite_and_checkpoint_selector() {
    let mut change = Change::default();
    change.swap(1, "Tree06");
    change.redirect(457);
    change.swap(0, "0");
    let mut change: Change = ron::from_str(&ron::to_string(&change).unwrap()).unwrap();
    assert_eq!(change.sprite.as_deref(), Some("tree06"));
    assert_eq!(change.hidden, Some(true));
    assert_eq!(change.event, Some(457));
    change.swap(1, "0");
    assert_eq!(change.hidden, Some(false));
    change.redirect(0);
    assert_eq!(change.hidden, Some(true));
    assert_eq!(change.event, Some(0));
}

#[test]
#[ignore = "uses the installed MM6 orchard sprites and OUTE3.EVT"]
fn orchard_swaps() {
    let game = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let map = openmm_data::odm::Odm::load(game.assets(), "oute3.odm").unwrap();
    let roster = openmm_data::assets::Decorations::load(game.assets(), &map.billboards).unwrap();
    let source = roster.iter().find(|d| d.event_id == 111).unwrap();
    let dest = source.replacement(game.assets(), "Tree06").unwrap();

    let evt = openmm_data::EvtFile::parse(game.assets(), "oute3").unwrap();
    let mut skins = Skins::default();
    let mut images = Assets::default();
    let mut materials = Assets::default();
    skins.prepare(&game, &evt, &mut images, &mut materials);
    let mut world = World::new();
    let transform = Transform::from_xyz(32., 150., 30.).with_rotation(Quat::from_rotation_y(1.2));
    let mut info = DecorationInfo::from_entry(
        source,
        transform.translation,
        source.width / 2.,
        source.height / 2.,
        None,
    );
    info.global_event = Some(415);
    let entity = world.spawn((transform, info, Visibility::Inherited)).id();
    let bundle = skins
        .change(
            &game,
            source,
            &dest,
            &mut world.get_mut::<DecorationInfo>(entity).unwrap(),
        )
        .unwrap();
    world.entity_mut(entity).insert(bundle);
    assert_eq!(world.get::<Transform>(entity), Some(&transform));
    assert_eq!(world.get::<Visibility>(entity), Some(&Visibility::Inherited));
    let info = world.get::<DecorationInfo>(entity).unwrap();
    assert_eq!(
        (info.declist_id, info.event_id, info.global_event),
        (dest.declist_id, 111, Some(415))
    );
    assert!(Arc::ptr_eq(
        info.mask.as_ref().unwrap(),
        &skins.0[&dest.declist_id].mask
    ));
    assert_eq!(
        world.get::<MeshMaterial3d<SpriteMaterial>>(entity).unwrap().0,
        skins.0[&dest.declist_id].material
    );
}
