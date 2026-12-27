//! Keep Wizard Eye dots inside the minimap crop by parenting to its scrolling image.
use super::{bindings::MinimapBinding, indoor_map::MapCache};
use crate::mm6::game::{
    actors::{
        Actor,
        combat::ActorDead,
        projectile::{DropItem, Flight},
    },
    interaction::DecorationInfo,
    save::ActiveSave,
    state::GameTime,
};
use bevy::prelude::*;
use openmm_data::save::buffs::PartyBuff;

#[derive(Component)]
pub(super) struct Dot;

#[test]
fn markers_follow_the_same_coordinates_as_the_map() {
    let node = position(super::indoor_map::Projection::default().locate(Vec3::ZERO));
    assert_eq!(node.left, Val::Percent(50.));
    assert_eq!(node.top, Val::Percent(50.));
}

fn position(point: Vec2) -> Node {
    let point = point * 100.;
    Node {
        position_type: PositionType::Absolute,
        left: Val::Percent(point.x),
        top: Val::Percent(point.y),
        width: Val::Px(3.),
        height: Val::Px(3.),
        ..default()
    }
}

pub(super) fn update(
    mut commands: Commands,
    save: Res<ActiveSave>,
    clock: Res<GameTime>,
    cache: Res<MapCache>,
    map: Query<(Entity, Option<&super::modern_hud::map::RoundMap>), With<MinimapBinding>>,
    actors: Query<(&Actor, &Transform, Has<ActorDead>)>,
    ground: Query<&Transform, (With<DropItem>, Without<Flight>)>,
    decorations: Query<&DecorationInfo>,
    mut dots: Query<(&mut Node, &mut BackgroundColor, &mut Visibility), With<Dot>>,
) {
    let Ok((parent, round)) = map.single() else { return };
    let mut existing = dots.iter_mut();
    let mut mark = |point, color| {
        let location = cache.projection.locate(point);
        let node = if let Some(map) = round {
            let Some(local) = map.marker(location) else { return };
            position(local)
        } else {
            position(location)
        };
        if let Some((mut pos, mut tint, mut visibility)) = existing.next() {
            pos.set_if_neq(node);
            tint.set_if_neq(BackgroundColor(color));
            visibility.set_if_neq(Visibility::Inherited);
        } else {
            commands.spawn((
                ChildOf(parent),
                Dot,
                node,
                BackgroundColor(color),
                bevy::ui::FocusPolicy::Pass,
            ));
        }
    };
    if cache.hud.is_some()
        && let Some(buff) = save.party.buff(PartyBuff::Eye, clock.total_minutes())
    {
        for (actor, tf, dead) in &actors {
            let color = if dead || actor.hp <= 0 {
                Color::srgb(1., 1., 0.)
            } else if actor.hostile {
                Color::srgb(1., 0., 0.)
            } else {
                Color::srgb(0., 1., 0.)
            };
            mark(tf.translation, color);
        }
        if buff.mastery >= 2 {
            for tf in &ground {
                mark(tf.translation, Color::srgb(0.3, 0.65, 1.));
            }
        }
        if buff.mastery >= 3 {
            for dec in &decorations {
                if dec.event_id != 0 {
                    mark(dec.position, Color::srgb(0., 1., 1.));
                }
            }
        }
    }
    for (_, _, mut visibility) in existing {
        visibility.set_if_neq(Visibility::Hidden);
    }
}
