//! Render the MM6 interface animations. Gameplay owns buff availability and movement.
use super::{
    REF_H, REF_W,
    elements::screen_image,
    runtime::{ScreenLayer, ScreenLayers},
    ui_assets::{UiAssets, hud_sampler},
};
use crate::mm6::{
    assets::GameAssets,
    game::{
        player::WaterWalking,
        save::ActiveSave,
        state::{GameTime, WorldState},
        ui::{UiState, is_world_mode},
    },
    system::config::GameConfig,
};
use bevy::prelude::*;
use openmm_data::{
    assets::interface::hud::{Animation, Art, Source},
    save::buffs::PartyBuff,
    utils::time::TICKS_PER_REAL_SECOND,
};
use std::sync::Arc;

#[cfg(test)]
mod tests;

struct Frame {
    handle: Handle<Image>,
    node: Node,
}

#[derive(Component)]
pub(super) struct Effect {
    animation: Arc<Animation>,
    frames: Vec<Frame>,
}

struct Artwork<'a> {
    ui: &'a mut UiAssets,
    assets: &'a GameAssets,
    images: &'a mut Assets<Image>,
    cfg: &'a GameConfig,
}

impl Artwork<'_> {
    fn load(&mut self, animation: &Animation, art: &Art) -> Option<Frame> {
        let handle = match art {
            Art::Icon(name) => {
                super::load_texture_with_transparency(name, "cyan", self.ui, self.assets, self.images, self.cfg)?
            }
            Art::Sprite { name, palette } => {
                let sprite = self.assets.lod().sprite_with_palette(name, *palette)?;
                let mut image = crate::mm6::assets::dynamic_to_bevy_image(sprite);
                image.sampler = hud_sampler(self.cfg);
                self.images.add(image)
            }
        };
        let size = self.images.get(&handle)?.size();
        let (x, y) = animation.top_left(size.x as i32, size.y as i32);
        let node = Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(x as f32 * 100. / REF_W),
            top: Val::Percent(y as f32 * 100. / REF_H),
            width: Val::Percent(size.x as f32 * 100. / REF_W),
            height: Val::Percent(size.y as f32 * 100. / REF_H),
            ..default()
        };
        Some(Frame { handle, node })
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    layer: &ScreenLayer,
    ui: &mut UiAssets,
    assets: &GameAssets,
    images: &mut Assets<Image>,
    cfg: &GameConfig,
) {
    let mut art = Artwork {
        ui,
        assets,
        images,
        cfg,
    };
    for animation in &assets.data().interface.hud {
        // These flashes are anchored to the original panel, not the compact counters.
        if art.ui.modern_hud && matches!(animation.source, Source::Food | Source::Gold) {
            continue;
        }
        let frames = animation
            .art()
            .map(|a| art.load(animation, a))
            .collect::<Option<Vec<_>>>();
        let Some(frames) = frames else {
            warn!("Missing HUD artwork for {:?}", animation.source);
            continue;
        };
        let mut entity = commands.spawn((
            layer.clone(),
            ZIndex(6),
            Visibility::Hidden,
            bevy::ui::FocusPolicy::Pass,
            screen_image(None),
            Node::default(),
            Effect {
                animation: animation.clone(),
                frames,
            },
        ));
        match animation.source {
            Source::Food | Source::Gold => {
                entity.insert(Flash::default());
            }
            Source::World(_) => {
                entity.insert(Motion::default());
            }
            Source::Panel(_) => {}
        }
    }
}

#[derive(Component, Default)]
pub(super) struct Flash {
    previous: Option<i32>,
    started: Option<u64>,
}

impl Flash {
    fn elapsed(&mut self, value: i32, ticks: u64, duration: u64) -> Option<u64> {
        if self.previous.replace(value).is_some_and(|last| last != value) {
            self.started = Some(ticks);
        }
        let elapsed = ticks.checked_sub(self.started?)?;
        (elapsed < duration).then_some(elapsed)
    }
}

// 0x436F01 holds the current frame while the movement flag is clear.
// Removing the buff resets its phase. Entering a menu only hides it.
#[derive(Component, Default)]
pub(super) struct Motion(std::time::Duration);

impl Motion {
    fn elapsed(&mut self, active: bool, moving: bool, delta: std::time::Duration) -> Option<u64> {
        if !active {
            self.0 = std::time::Duration::ZERO;
            return None;
        }
        if moving {
            self.0 += delta;
        }
        Some((self.0.as_secs_f64() * TICKS_PER_REAL_SECOND as f64) as u64)
    }
}

type Indicators<'w, 's> = Query<
    'w,
    's,
    (
        &'static Effect,
        Option<&'static mut Flash>,
        Option<&'static mut Motion>,
        &'static mut ImageNode,
        &'static mut Node,
        &'static mut Visibility,
    ),
>;

pub(super) fn update(
    (ui, layers): (Res<UiState>, Res<ScreenLayers>),
    world: Res<WorldState>,
    save: Res<ActiveSave>,
    clock: Res<GameTime>,
    time: Res<Time>,
    water: Option<Res<WaterWalking>>,
    mut query: Indicators,
) {
    let in_world = is_world_mode(ui, Some(layers));
    let ticks = (time.elapsed_secs_f64() * TICKS_PER_REAL_SECOND as f64) as u64;
    let active = |kind| save.party.buff(kind, clock.total_minutes()).is_some();
    for (effect, flash, motion, mut image, mut node, mut vis) in &mut query {
        let animation = &effect.animation;
        let elapsed = match animation.source {
            Source::Food => flash.and_then(|mut f| f.elapsed(world.game_vars.food, ticks, animation.ticks())),
            Source::Gold => flash.and_then(|mut f| f.elapsed(world.game_vars.gold, ticks, animation.ticks())),
            Source::Panel(kind) => active(kind).then(|| clock.ticks()),
            Source::World(kind) => {
                let moving = match kind {
                    PartyBuff::WaterWalk => matches!(water.as_deref(), Some(WaterWalking::Walking)),
                    PartyBuff::Fly => world.game_vars.flying,
                    _ => false,
                };
                motion
                    .and_then(|mut m| m.elapsed(active(kind), moving && in_world, time.delta()))
                    .filter(|_| in_world)
            }
        };
        let current = elapsed
            .and_then(|t| animation.frame(t))
            .and_then(|i| effect.frames.get(i));
        vis.set_if_neq(if current.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if let Some(frame) = current
            && image.image != frame.handle
        {
            image.image = frame.handle.clone();
            node.set_if_neq(frame.node.clone());
        }
    }
}
