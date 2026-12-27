//! Ready lights reflect the party's danger level. Only the animated rim follows selection.
use super::{ImageElement, ui_assets::UiAssets};
use crate::mm6::game::events::reactions::PortraitEffect;
use crate::mm6::{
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
use openmm_data::assets::portraits::Sparkle;
use openmm_data::assets::portraits::{Threat, active_frame};

#[derive(Component)]
pub(super) struct Marker {
    member: usize,
    art: Art,
}
enum Art {
    Rim(Vec<Handle<Image>>),
    Sparkles([Vec<Handle<Image>>; 3]),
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
        } else if kind == "party.sparkle" {
            let mut load = |key: &str| group_cycle(img.bindings.get(key)?, assets, images, cfg);
            Art::Sparkles([load("vital")?, load("temporary")?, load("permanent")?])
        } else {
            let cycle = sprite_cycle(img, assets, images, cfg)?;
            Art::Rim(cycle)
        };
        Some(Self { member, art })
    }
}
type NearbyActors<'w, 's> =
    Query<'w, 's, (&'static Transform, &'static Actor), (Without<DyingTimer>, Without<ActorDead>)>;

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct PortraitTimers<'w, 's> {
    time: Res<'w, Time>,
    effects: MessageReader<'w, 's, PortraitEffect>,
    starts: Local<'s, [Option<(Sparkle, f64)>; 4]>,
}

pub(super) fn update(
    party: Res<Party>,
    save: Res<ActiveSave>,
    settings: Res<PlayerSettings>,
    PortraitTimers {
        time,
        mut effects,
        mut starts,
    }: PortraitTimers,
    player: Query<&Transform, With<Player>>,
    actors: NearbyActors,
    mut markers: Query<(&Marker, &mut ImageNode, &mut Visibility)>,
) {
    if markers.is_empty() {
        return;
    }
    let now = time.elapsed_secs_f64();
    for effect in effects.read() {
        if let Some(slot) = starts.get_mut(effect.member) {
            *slot = Some((effect.sparkle, now));
        }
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
            Art::Sparkles(groups) => starts[i].and_then(|(kind, start)| {
                let frames = &groups[kind as usize];
                kind.frame(now - start, frames.len()).map(|index| &frames[index])
            }),
            Art::Rim(frames) if party.active == i => Some(&frames[active_frame(time.elapsed_secs_f64(), frames.len())]),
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

// The portrait rim and turn indicators share the DSFT timer (0x444130).
// Repeating handles keeps the original per-frame durations without
// uploading duplicate textures.
fn sprite_cycle(
    img: &ImageElement,
    assets: &GameAssets,
    images: &mut Assets<Image>,
    cfg: &GameConfig,
) -> Option<Vec<Handle<Image>>> {
    group_cycle(img.bindings.get("group")?, assets, images, cfg)
}

fn group_cycle(
    group: &str,
    assets: &GameAssets,
    images: &mut Assets<Image>,
    cfg: &GameConfig,
) -> Option<Vec<Handle<Image>>> {
    let mut cycle = Vec::new();
    for frame in assets.data().dsft.group(group) {
        let pic = assets
            .lod()
            .sprite_with_palette(&frame.sprite_name()?, frame.palette_id as u16)?;
        let mut image = crate::mm6::assets::dynamic_to_bevy_image(pic);
        image.sampler = super::ui_assets::hud_sampler(cfg);
        let handle = images.add(image);
        cycle.extend(std::iter::repeat_n(handle, frame.time.max(1) as usize));
    }
    if cycle.is_empty() {
        return None;
    }

    Some(cycle)
}

#[derive(Component)]
pub(super) struct TurnIndicator {
    ready: bool,
    frames: Vec<Handle<Image>>,
}

impl TurnIndicator {
    pub fn load(
        ready: bool,
        img: &ImageElement,
        assets: &GameAssets,
        images: &mut Assets<Image>,
        cfg: &GameConfig,
    ) -> Option<Self> {
        Some(Self {
            ready,
            frames: sprite_cycle(img, assets, images, cfg)?,
        })
    }
}

pub(super) fn turn_indicator(
    party: Res<Party>,
    save: Res<ActiveSave>,
    round: Res<crate::mm6::game::player::party::turns::Round>,
    flights: Query<&crate::mm6::game::actors::projectile::Flight>,
    time: Res<Time>,
    mut indicators: Query<(&TurnIndicator, &mut ImageNode, &mut Visibility)>,
) {
    if indicators.is_empty() {
        return;
    }
    let ready = round.awaiting_input(&party, &save) && !flights.iter().any(|f| f.combat());
    for (indicator, mut image, mut visibility) in &mut indicators {
        let visible = indicator.ready == ready;
        visibility.set_if_neq(if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if visible {
            let frame = &indicator.frames[active_frame(time.elapsed_secs_f64(), indicator.frames.len())];
            if image.image != *frame {
                image.image = frame.clone();
            }
        }
    }
}
