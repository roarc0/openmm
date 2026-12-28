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
    Sparkles([Vec<Handle<Image>>; 9]),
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
            Art::Sparkles([
                load("vital")?,
                load("temporary")?,
                load("permanent")?,
                load("affliction")?,
                load("illness")?,
                load("equipment")?,
                load("incapacitation")?,
                load("fatal")?,
                load("drain")?,
            ])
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
        let name = frame.sprite_name()?;
        let Some(mut pic) = assets.lod().sprite_with_palette(&name, frame.palette_id as u16) else {
            // VI references a missing final frame in over05. Keep the playable prefix.
            if group == "over05" && !cycle.is_empty() && !frame.is_not_group_end() {
                break;
            }
            return None;
        };
        // Status overlays cover the face, while spell overlays also cover the rim.
        if (pic.width(), pic.height()) == (59, 79)
            && matches!(group, "dm01" | "dm02" | "dm03" | "dm04" | "over04" | "over05")
        {
            let mut canvas = image::DynamicImage::new_rgba8(69, 90);
            image::imageops::overlay(&mut canvas, &pic, 4, 5);
            pic = canvas;
        }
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

#[test]
#[ignore = "uses installed MM6 portrait overlays"]
fn monster_overlays_load_at_portrait_size_and_stop() {
    let a = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut images = Assets::default();
    for group in ["dm01", "dm02", "dm03", "dm04", "over04", "over05"] {
        let frames = group_cycle(group, &a, &mut images, &GameConfig::default()).unwrap();
        let mut length = 0;
        for frame in a.data().dsft.group(group) {
            let name = frame.sprite_name().unwrap();
            if name.eq_ignore_ascii_case("oval10f") && a.lod().sprite(&name).is_none() {
                continue;
            }
            length += frame.time.max(1) as usize;
        }
        assert_eq!(frames.len(), length, "{group}");
        for handle in &frames {
            let image = images.get(handle).unwrap();
            assert_eq!((image.width(), image.height()), (69, 90));
        }
        assert_eq!(Sparkle::Illness.frame(length as f64 / 16., length), None);
    }
}

#[test]
#[ignore = "uses installed MM6 portrait icons"]
fn hud_resolves_dead_and_eradicated_portraits_and_restores_faces() {
    use super::{PropertyRegistry, ScreenElement, interpolate};
    use crate::mm6::{
        GameState,
        game::{
            sound::effects::test_hud,
            ui::party_creation::{PartyCreationState, update_party_creation_registry},
        },
    };
    let mut app = App::new();
    app.insert_resource(State::new(GameState::Game))
        .insert_resource(GameAssets::new(openmm_data::get_data_path().into()).unwrap())
        .init_resource::<Party>()
        .init_resource::<PropertyRegistry>()
        .init_resource::<PartyCreationState>()
        .add_systems(Update, update_party_creation_registry);
    let hud = test_hud();
    for mask in [1 << 14, 1 << 16, 0] {
        for member in &mut app.world_mut().resource_mut::<Party>().members {
            member.conditions = mask;
        }
        app.update();
        let w = app.world();
        let mut seen = [false; 4];
        for element in &hud.screens["ingame"].elements {
            let ScreenElement::Image(img) = element else { continue };
            if img.bindings.get("source").map(String::as_str) != Some("party.portrait") {
                continue;
            }
            let i = img.bindings["member"].parse::<usize>().unwrap();
            let texture = interpolate(
                img.texture_for_state("default").unwrap(),
                w.resource::<PropertyRegistry>(),
            );
            let member = &w.resource::<Party>().members[i];
            assert_eq!(texture, member.portrait.status_texture(member.expression, mask));
            seen[i] = true;
        }
        assert_eq!(seen, [true; 4]);
    }
}
