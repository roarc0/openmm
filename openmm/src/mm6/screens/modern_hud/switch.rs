//! Swap only the active HUD layers, keeping camera, modal stack and game state.
use super::super::{
    load_screen,
    runtime::{ScreenLayer, ScreenLayers},
    setup::spawn_layer,
    ui_assets::UiAssets,
};
use crate::{mm6::assets::GameAssets, system::config::GameConfig};
use bevy::prelude::*;

pub(crate) fn refresh(
    mut commands: Commands,
    cfg: Res<GameConfig>,
    mut ui: ResMut<UiAssets>,
    assets: Res<GameAssets>,
    mut layers: ResMut<ScreenLayers>,
    roots: Query<(Entity, &ScreenLayer), Without<ChildOf>>,
    (mut images, mut audio): (ResMut<Assets<Image>>, ResMut<Assets<AudioSource>>),
) {
    let modern = cfg.use_modern_hud();
    if ui.modern_hud == modern || !layers.screens.contains_key("ingame") {
        return;
    }

    // Decode both before removing anything. A broken screen must leave
    // the current layout and its matching viewport intact.
    let replacements = ["ingame", "playing"]
        .into_iter()
        .filter(|id| layers.screens.contains_key(*id))
        .map(load_screen)
        .collect::<Result<Vec<_>, _>>();
    let screens = match replacements {
        Ok(screens) => screens,
        Err(error) => {
            error!("Cannot switch HUD: {error}");
            return;
        }
    };
    ui.modern_hud = modern;
    for mut screen in screens {
        if modern {
            super::arrange(&mut screen);
        }
        for (entity, layer) in &roots {
            if layer.0 == screen.id {
                commands.entity(entity).despawn();
            }
        }
        spawn_layer(&screen, &mut commands, &mut ui, &assets, &mut images, &mut audio, &cfg);
        layers.screens.insert(screen.id.clone(), screen);
    }
}

#[test]
#[ignore = "requires installed MM6 archives"]
fn live_toggle_restores_classic_without_replacing_camera_or_modal() {
    use crate::{
        mm6::screens::{hud_effects::Flash, runtime::ScreenCrosshair},
        system::config::Profile,
    };
    let mut app = App::new();
    let mut cfg = GameConfig::default();
    cfg.apply_profile(Profile::Modern);
    app.insert_resource(cfg)
        .insert_resource(GameAssets::new(openmm_data::get_data_path().into()).unwrap())
        .init_resource::<UiAssets>()
        .init_resource::<Assets<Image>>()
        .init_resource::<Assets<AudioSource>>()
        .init_resource::<ScreenLayers>()
        .add_systems(Update, refresh);
    let mut layers = app.world_mut().resource_mut::<ScreenLayers>();
    let ids = ["ingame", "playing", "ingame_menu_options"];
    for id in ids {
        layers.order.push(id.into());
        layers.screens.insert(id.into(), load_screen(id).unwrap());
    }
    let camera = app.world_mut().spawn((Camera2d, ScreenLayer("__camera__".into()))).id();
    let modal = app.world_mut().spawn(ScreenLayer("ingame_menu_options".into())).id();
    for enabled in [true, false, true, false] {
        app.world_mut().resource_mut::<GameConfig>().modern_hud = enabled;
        app.update();
        let world = app.world_mut();
        assert!(world.get_entity(camera).is_ok() && world.get_entity(modal).is_ok());
        assert_eq!(world.query::<&ScreenCrosshair>().iter(world).count(), 1);
        let flashes = world.query::<&Flash>().iter(world).count();
        assert_eq!(flashes, if enabled { 0 } else { 2 }, "compact HUD enabled = {enabled}");
        let layers = world.resource::<ScreenLayers>();
        assert_eq!(layers.order, ids);
        assert_eq!(layers.top_modal_id(), Some("ingame_menu_options"));
        assert_eq!(
            layers.screens["ingame"].elements.iter().any(|e| e.id() == "clock"),
            enabled
        );
        if !enabled {
            for id in ["ingame", "playing"] {
                assert_eq!(
                    ron::to_string(&layers.screens[id]).unwrap(),
                    ron::to_string(&load_screen(id).unwrap()).unwrap()
                );
            }
        }
    }
}
