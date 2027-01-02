//! Travel spells hand off map transitions to the normal EVT queue.
//! A destination picker submits a second cast for validation and payment.
mod picker;
#[cfg(test)]
mod tests;
use super::{EventQueue, casting};
use crate::mm6::{
    assets::GameAssets,
    game::{
        player::{
            Player, PlayerCamera, PlayerPhysics, PlayerSettings,
            party::{Party, creation::SplitMix64},
        },
        save::{ActiveSave, bevy_to_mm6_direction, bevy_to_mm6_position},
        state::GameTime,
    },
    screens::{PropertyRegistry, PropertySource},
};
use bevy::{ecs::system::SystemParam, prelude::*};
use openmm_data::{
    evt::GameEvent,
    save::{buffs::PartyBuff, travel::*},
    utils::time::TICKS_PER_MINUTE,
};
pub(crate) use picker::select;
const TOWN: &str = "town_portal";
const SET: &str = "beacon_set";
const RECALL: &str = "beacon_recall";

#[derive(Resource, Default)]
pub(crate) struct Picker {
    caster: usize,
    spell: usize,
    scroll: Option<openmm_data::save::inventory::equipment::InspectedItem>,
    count: usize,
    choice: Option<(&'static str, usize)>,
}
#[derive(SystemParam)]
pub(crate) struct Travel<'w, 's> {
    player: Query<'w, 's, (&'static Transform, &'static mut PlayerPhysics), With<Player>>,
    camera: Query<'w, 's, &'static Transform, With<PlayerCamera>>,
    settings: Option<Res<'w, PlayerSettings>>,
    queue: Option<ResMut<'w, EventQueue>>,
    picker: Option<ResMut<'w, Picker>>,
    registry: Option<ResMut<'w, PropertyRegistry>>,
    air: Option<ResMut<'w, crate::mm6::game::player::air::AirMagic>>,
}
impl Travel<'_, '_> {
    pub fn cast(
        &mut self,
        id: usize,
        level: i16,
        rank: usize,
        party: &mut Party,
        save: &mut ActiveSave,
        clock: &GameTime,
        indoor: bool,
        scroll: Option<openmm_data::save::inventory::equipment::InspectedItem>,
        assets: &GameAssets,
        close: &mut Vec<String>,
    ) -> bool {
        let caster = party.active;
        let now = clock.total_minutes();
        let skill = level.max(1) as u64;
        match id {
            19 | 21 => {
                let (Ok((tf, mut physics)), Some(air)) = (self.player.single_mut(), self.air.as_deref_mut()) else {
                    return false;
                };
                if id == 19 {
                    let Some(settings) = self.settings.as_ref() else {
                        return false;
                    };
                    return air.jump(tf, &mut physics, settings);
                }
                if indoor {
                    return false;
                }
                save.party.grant_buff(
                    PartyBuff::Fly,
                    rank as u16 + 1,
                    now + flight_minutes(rank, skill),
                    caster,
                );
                air.takeoff(now);
                return true;
            }
            31 | 33 => {}
            _ => return false,
        }
        let Some(p) = self.picker.as_deref_mut() else {
            return false;
        };
        let portals = &assets.data().portals;
        let map = save.map_name.filename();
        let is_portal = id == 31;
        let count = if is_portal { portals.0.len() } else { beacon_slots(rank) };
        let choice = p
            .choice
            .take()
            .filter(|(panel, i)| p.caster == caster && p.spell == id && *i < count && (*panel == TOWN) == is_portal);
        if is_portal
            && choice.is_none()
            && (count == 0 || !portal_success(rank, level, indoor, SplitMix64::seeded().index(100)))
        {
            return false;
        }
        let destination = if is_portal && rank < 2 {
            portals.last(&save.party).cloned()
        } else if let Some((panel, i)) = choice {
            close.push(format!(r#"HideScreen("{panel}")"#));
            match panel {
                TOWN => portals.0.get(i).map(|(_, d)| d.clone()),
                SET => {
                    let (Ok((tf, _)), Some(settings)) = (self.player.single(), self.settings.as_ref()) else {
                        return false;
                    };
                    let Ok(camera) = self.camera.single() else { return false };
                    let d = Destination {
                        map,
                        position: bevy_to_mm6_position(tf.translation - Vec3::Y * settings.eye_height),
                        direction: bevy_to_mm6_direction(tf.rotation.to_euler(EulerRot::YXZ).0),
                        pitch: crate::mm6::game::map::coords::bevy_to_mm6_pitch(
                            camera.rotation.to_euler(EulerRot::YXZ).1,
                        ) as i16,
                    };
                    return save.party.characters[caster].mark_until_tick(
                        assets.assets(),
                        i,
                        &d,
                        clock
                            .ticks()
                            .saturating_add(beacon_minutes(rank, skill) * TICKS_PER_MINUTE),
                    );
                }
                RECALL => save.party.characters[caster]
                    .recall_at_tick(assets.assets(), i, clock.ticks())
                    .map(|(d, _)| d),
                _ => None,
            }
        } else {
            let Some(reg) = self.registry.as_mut() else {
                return false;
            };
            *p = Picker {
                caster,
                spell: id,
                scroll,
                count,
                choice: None,
            };
            let panel = if is_portal { TOWN } else { SET };
            reg.register(Box::new(picker::Labels::new(
                assets,
                &save.party.characters[caster],
                clock.ticks(),
                count,
            )));
            close.push(format!(r#"ShowScreen("{panel}")"#));
            return false;
        };
        let (Some(d), Some(queue)) = (destination, self.queue.as_mut()) else {
            return false;
        };
        let [x, y, z] = d.position;
        let map_name = if map.eq_ignore_ascii_case(&d.map) {
            "0".into()
        } else {
            d.map
        };
        let movement = GameEvent::MoveToMap {
            x,
            y,
            z,
            direction: d.direction,
            pitch: d.pitch.into(),
            vertical_speed: 0,
            house_id: 0,
            icon: 0,
            map_name,
        };
        if is_portal {
            queue.push_single(movement);
        } else {
            queue.push_beacon(movement);
        }
        true
    }
}
pub(crate) fn remember_town(mut save: ResMut<ActiveSave>, assets: Res<GameAssets>) {
    let map = save.map_name.filename();
    assets.data().portals.visit(&mut save.party, &map);
}
