//! Indoor touch triggers. Direct activation shares the world interaction ray.
use super::types::TouchTriggerFaces;
use crate::mm6::game::events::{EventQueue, MapEvents};
use bevy::prelude::*;

/// Check player proximity to touch-triggered faces and dispatch events.
pub(crate) fn indoor_touch_trigger_system(
    player_query: Query<&Transform, With<crate::mm6::game::player::Player>>,
    mut touch_triggers: Option<ResMut<TouchTriggerFaces>>,
    map_events: Option<Res<MapEvents>>,
    mut event_queue: ResMut<EventQueue>,
) {
    let Some(ref mut triggers) = touch_triggers else { return };
    if triggers.faces.is_empty() {
        return;
    }
    let Ok(player_tf) = player_query.single() else { return };
    let player_pos = player_tf.translation;

    // Collect events to fire (avoids borrow conflict with fired set)
    let to_fire: Vec<u16> = triggers
        .faces
        .iter()
        .filter(|f| !triggers.fired.contains(&f.event_id))
        .filter(|f| player_pos.distance(f.center) <= f.radius)
        .map(|f| f.event_id)
        .collect();

    if let Some(me) = map_events.as_ref()
        && let Some(evt) = me.evt.as_ref()
    {
        for eid in &to_fire {
            info!("Touch trigger: event_id={}", eid);
            event_queue.push_all(*eid, evt);
        }
    }
    for eid in to_fire {
        triggers.fired.insert(eid);
    }

    // Reset fired events when player moves away (allows re-triggering)
    let still_near: std::collections::HashSet<u16> = triggers
        .faces
        .iter()
        .filter(|f| triggers.fired.contains(&f.event_id) && player_pos.distance(f.center) <= f.radius * 1.5)
        .map(|f| f.event_id)
        .collect();
    triggers.fired = still_near;
}
