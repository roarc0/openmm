//! Ready lights reflect the party's danger level. Only the animated rim follows selection.
use super::{ImageElement, ui_assets::UiAssets};
use crate::{
    assets::GameAssets,
    game::{
        actors::{
            Actor,
            combat::{ActorDead, DyingTimer},
        },
        player::{Player, PlayerSettings, party::Party},
        save::ActiveSave,
    },
    system::config::GameConfig,
};
use bevy::prelude::*;
use openmm_data::assets::portraits::{FRAME_RATE, Threat};

#[derive(Component)]
pub(super) struct Marker {
    member: usize,
    art: Art,
}
enum Art {
    Rim(Vec<Handle<Image>>),
    Ready([Handle<Image>; 3]),
}
impl Marker {
    pub fn load(
        kind: &str,
        img: &ImageElement,
        ui: &mut UiAssets,
        assets: &GameAssets,
        images: &mut Assets<Image>,
        cfg: &GameConfig,
    ) -> Option<Self> {
        let member = img.bindings.get("member")?.parse::<usize>().ok().filter(|&i| i < 4)?;
        let art = if kind == "party.ready" {
            let mut load =
                |key| super::load_texture_with_transparency(img.texture_for_state(key)?, "", ui, assets, images, cfg);
            Art::Ready([load("default")?, load("yellow")?, load("red")?])
        } else {
            let mut cycle = Vec::new();
            for frame in assets.data().dsft.group(img.bindings.get("group")?) {
                let pic = assets
                    .lod()
                    .sprite_with_palette(&frame.sprite_name()?, frame.palette_id as u16)?;
                let mut image = crate::assets::dynamic_to_bevy_image(pic);
                image.sampler = super::ui_assets::hud_sampler(cfg);
                let handle = images.add(image);
                cycle.extend(std::iter::repeat_n(handle, frame.time.max(1) as usize));
            }
            if cycle.is_empty() {
                return None;
            }
            Art::Rim(cycle)
        };
        Some(Self { member, art })
    }
}
pub(super) fn update(
    party: Res<Party>,
    save: Res<ActiveSave>,
    settings: Res<PlayerSettings>,
    time: Res<Time>,
    player: Query<&Transform, With<Player>>,
    actors: Query<(&Transform, &Actor), (Without<DyingTimer>, Without<ActorDead>)>,
    mut markers: Query<(&Marker, &mut ImageNode, &mut Visibility)>,
) {
    if markers.is_empty() {
        return;
    }
    let mut danger = Threat::Clear;
    if let Ok(player) = player.single() {
        let feet = player.translation - Vec3::Y * settings.eye_height;
        for (transform, actor) in &actors {
            if !actor.hostile || actor.hp <= 0 {
                continue;
            }
            let delta = (transform.translation - Vec3::Y * actor.sprite_half_height - feet)
                .abs()
                .as_uvec3();
            danger = danger.max(Threat::at(delta.to_array(), actor.collision_radius as u32));
            if danger == Threat::Red {
                break;
            }
        }
    }
    for (marker, mut image, mut vis) in &mut markers {
        let i = marker.member;
        let handle = match &marker.art {
            Art::Rim(frames) if party.active == i => {
                Some(&frames[(time.elapsed_secs_f64() * FRAME_RATE) as usize % frames.len()])
            }
            Art::Ready(handles) if party.capable(i) && save.party.characters[i].recovery_delay <= 0 => Some(
                &handles[match danger {
                    Threat::Clear => 0,
                    Threat::Yellow => 1,
                    Threat::Red => 2,
                }],
            ),
            _ => None,
        };
        let next = if handle.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *vis != next {
            *vis = next
        }
        if let Some(h) = handle
            && image.image != *h
        {
            image.image = h.clone()
        }
    }
}
