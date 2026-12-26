//! Runtime decoration selectors and visual overrides, keyed by source slot, not spawn order.
use crate::{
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
use bevy::prelude::*;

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

pub(super) fn initialize(
    map: Res<CurrentMap>,
    game: Res<GameAssets>,
    mut world: ResMut<WorldState>,
    indoor: Option<Res<PreparedIndoorWorld>>,
    outdoor: Option<Res<PreparedWorld>>,
) {
    let entries = if map.0.is_indoor() {
        indoor.as_ref().map(|p| &p.decorations)
    } else {
        outdoor.as_ref().map(|p| &p.decorations)
    };
    let Some(entries) = entries else { return };
    world.game_vars.decorations.entry(map.0.to_string()).or_insert_with(|| {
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

pub(crate) fn apply(
    mut commands: Commands,
    map: Res<CurrentMap>,
    world: Res<WorldState>,
    game: Res<GameAssets>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<SpriteMaterial>>,
    mut meshes: ResMut<Assets<Mesh>>,
    cfg: Res<crate::system::config::GameConfig>,
    indoor: Option<Res<PreparedIndoorWorld>>,
    outdoor: Option<Res<PreparedWorld>>,
    mut objects: Query<
        (
            Entity,
            &mut DecorationInfo,
            &mut Visibility,
            Option<&ChildOf>,
            Option<&DecorationTrigger>,
            Has<Refresh>,
        ),
        Or<(Added<DecorationInfo>, With<Refresh>)>,
    >,
) {
    let changes = world.game_vars.decorations.get(&map.0.to_string());
    let mut cache = DecSpriteCache::default();
    let mut sprite_cache = SpriteCache::default();
    let entries = if map.0.is_indoor() {
        indoor.as_ref().map(|m| &m.decorations)
    } else {
        outdoor.as_ref().map(|m| &m.decorations)
    };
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
        let [x, y, z] = source.position;
        let pos = crate::game::map::coords::mm6_position_to_bevy(x, y, z).into();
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
