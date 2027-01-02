//! VI uses one replaceable local slot. Capture the party synchronously and
//! query the outgoing scene when deferred commands run, before map teardown.
use super::*;
use openmm_data::utils::MapName;

#[derive(Resource)]
pub(crate) struct Autosaves(pub PathBuf);

impl ActiveSave {
    pub(crate) fn start_campaign(self, commands: &mut Commands) {
        self.enter(commands);
        commands.run_system_cached(initial);
    }
}

fn initial(slot: Option<Res<Autosaves>>, save: Res<ActiveSave>, mut ui: Option<ResMut<UiAssets>>) {
    let Some(slot) = slot else { return };
    let (mut world, mut party, mut time) = (WorldState::default(), Party::default(), GameTime::default());
    crate::mm6::game::save::load::populate_state_from_save(&save, &mut world, &mut party, &mut time);
    let mut snapshot = save.clone();
    freeze(&mut snapshot, &world, &party, &time);
    if store(&slot, snapshot).is_some()
        && let Some(ui) = ui.as_deref_mut()
    {
        ui.invalidate_save_preview("autosave");
    }
}

fn store(slot: &Autosaves, mut snapshot: ActiveSave) -> Option<PathBuf> {
    snapshot.header.save_name.clear();
    commit(&slot.0, snapshot, "autosave", true)
        .map_err(|e| error!("Could not autosave: {e}"))
        .ok()
}

pub(crate) fn departing(
    commands: &mut Commands,
    save: &ActiveSave,
    world: &WorldState,
    party: &Party,
    clock: &GameTime,
    destination: &MapName,
) {
    let source = &world.map.name;
    if source == destination
        || matches!(source, MapName::Indoor(name) if name == "zarena" || (name == "hive" && world.game_vars.has_qbit(180)))
    {
        return;
    }
    let mut snapshot = Box::new(save.clone());
    freeze(&mut snapshot, world, party, clock);
    commands.run_system_cached_with(leaving, snapshot);
}

#[derive(bevy::ecs::system::SystemParam)]
struct DepartureScene<'w, 's> {
    doors: Option<Res<'w, crate::mm6::game::map::indoor::BlvDoors>>,
    actors: super::super::actors::LiveActors<'w, 's>,
    drops: super::super::LiveDrops<'w, 's>,
    player: Query<'w, 's, &'static Transform, With<Player>>,
    camera: Query<'w, 's, &'static Transform, With<crate::mm6::game::player::PlayerCamera>>,
    settings: Option<Res<'w, PlayerSettings>>,
}

fn leaving(
    In(mut snapshot): In<Box<ActiveSave>>,
    slot: Option<Res<Autosaves>>,
    DepartureScene {
        doors,
        actors,
        drops,
        player,
        camera,
        settings,
    }: DepartureScene,
    mut commands: Commands,
    mut ui: Option<ResMut<UiAssets>>,
) {
    let Some(slot) = slot else { return };
    let (Ok(player), Some(settings)) = (player.single(), settings) else {
        warn!("No player pose for departure autosave");
        return;
    };
    let mut feet = player_feet(*player, settings.eye_height);
    if snapshot.map_name.is_outdoor() {
        // Streaming can place the player beyond the seam before this frame.
        // Reload on the source side without immediately crossing back over.
        let edge = crate::mm6::game::map::outdoor::PLAY_WIDTH * 0.5 - 1.;
        feet.translation.x = feet.translation.x.clamp(-edge, edge);
        feet.translation.z = feet.translation.z.clamp(-edge, edge);
    }
    snapshot.update_from_transform(&feet);
    if let Ok(camera) = camera.single() {
        let (_, pitch, _) = camera.rotation.to_euler(EulerRot::YXZ);
        snapshot.party.look_angle = crate::mm6::game::map::coords::bevy_to_mm6_pitch(pitch);
    }
    let map = snapshot.map_name.clone();
    snapshot.session.actors.record(&map, &actors);
    snapshot.store_drops(&map, &drops);
    if let Some(doors) = doors {
        snapshot.record_doors(&map, &doors);
    }
    if let Some(path) = store(&slot, *snapshot)
        && let Some(ui) = ui.as_deref_mut()
    {
        ui.invalidate_save_preview("autosave");
        commands
            .spawn(bevy::render::view::screenshot::Screenshot::primary_window())
            .observe(thumbnail(path));
    }
}

#[cfg(test)]
pub(crate) struct Probe(pub PathBuf);

#[cfg(test)]
impl Probe {
    pub fn install(w: &mut World) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "openmm-autosave-{}-{}",
            std::process::id(),
            chrono::Utc::now().timestamp_nanos_opt().unwrap()
        ));
        fs::create_dir(&dir).unwrap();
        w.insert_resource(Autosaves(dir.clone()));
        Self(dir.join("autosave.mm6"))
    }
    pub fn read(&self) -> ActiveSave {
        ActiveSave::from_file(self.0.clone()).unwrap()
    }
}
#[cfg(test)]
impl Drop for Probe {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
        let _ = fs::remove_dir(self.0.parent().unwrap());
    }
}

#[test]
fn autosave_new_game_replaces_only_the_local_slot_and_loading_does_not_save() {
    let mut w = World::new();
    w.init_resource::<NextState<crate::mm6::GameState>>();
    let mut slot = Probe::install(&mut w);
    let imported = slot.0.with_extension("source");
    let source = super::super::test_template(&imported);
    let bytes = fs::read(&source).unwrap();
    let mut save = ActiveSave::from_file(source.clone()).unwrap();
    save.party.set_ticks(138240);
    save.party.gold = 200;
    save.clone().start_campaign(&mut w.commands());
    w.flush();
    assert_eq!(slot.read().party.gold, 200);
    let mixed = slot.0.with_file_name("AutoSave.Mm6");
    fs::rename(&slot.0, &mixed).unwrap();
    slot.0 = mixed;
    save.party.gold = 90;
    save.clone().enter(&mut w.commands());
    w.flush();
    assert_eq!(slot.read().party.gold, 200);
    save.start_campaign(&mut w.commands());
    w.flush();
    assert_eq!(slot.read().party.gold, 90);
    // Replacing a resumed autosave must read the source before the atomic rename.
    let mut resumed = slot.read();
    resumed.party.gold = 77;
    let dir = w.resource::<Autosaves>();
    assert!(store(dir, resumed.clone()).is_some());
    assert_eq!(slot.read().party.gold, 77);
    resumed.path = imported.join("missing.mm6");
    assert!(store(dir, resumed).is_none());
    assert_eq!(slot.read().party.gold, 77);
    assert_eq!(bytes, fs::read(&source).unwrap());
    fs::remove_file(source).unwrap();
    fs::remove_dir(imported).unwrap();
}

#[test]
#[ignore = "installed MM6 campaign and event dispatcher"]
fn autosave_uses_departure_pose_on_entry_and_exit_and_skips_excluded_moves() {
    use crate::mm6::game::{events::EventQueue, save::campaign_tests::campaign, ui::UiMode};
    use openmm_data::evt::GameEvent;
    let mut app = campaign();
    let w = app.world_mut();
    let slot = Probe::install(w);
    w.resource_mut::<UiState>().mode = UiMode::World;
    let eye = w.resource::<PlayerSettings>().eye_height;
    w.spawn((Player, Transform::from_xyz(13., eye + 19., -27.)));
    for (source, target, suppress, gold, expected) in [
        ("oute3.odm", "d01.blv", false, 101, 101),
        ("d01.blv", "oute3.odm", false, 102, 102),
        ("oute3.odm", "oute3.odm", false, 103, 102),
        ("zarena.blv", "oute3.odm", false, 104, 102),
        ("d01.blv", "oute3.odm", true, 105, 102),
        ("hive.blv", "oute3.odm", false, 106, 102),
    ] {
        let w = app.world_mut();
        let map = MapName::try_from(source).unwrap();
        w.resource_mut::<ActiveSave>().update_map(&map);
        let mut world = w.resource_mut::<WorldState>();
        world.map.name = map.clone();
        world.game_vars.gold = gold;
        if source == "hive.blv" {
            world.game_vars.set_qbit(180);
        }
        let movement = GameEvent::MoveToMap {
            x: 600,
            y: 800,
            z: 123,
            direction: 512,
            pitch: 0,
            vertical_speed: 0,
            house_id: 0,
            icon: 0,
            map_name: target.into(),
        };
        let mut q = w.resource_mut::<EventQueue>();
        if suppress {
            q.push_without_autosave(movement);
        } else {
            q.push_single(movement);
        }
        app.update();
        assert_eq!(app.world().resource::<ActiveSave>().map_name.filename(), target);
        let saved = slot.read();
        assert_eq!(saved.party.gold, expected);
        if expected == gold {
            assert_eq!(saved.map_name, map);
            assert_eq!(saved.party.position, [13, 27, 19]);
        }
    }
}

#[test]
#[ignore = "installed MM6 campaign equipment and new.lod"]
fn autosave_both_creation_paths_keep_the_starting_party() {
    use crate::mm6::{GameState, assets::GameAssets};
    let assets = GameAssets::new(openmm_data::get_data_path().into()).unwrap();
    let mut w = World::new();
    w.init_resource::<NextState<GameState>>();
    let slot = Probe::install(&mut w);
    for quick in [true, false] {
        let mut save = ActiveSave::new_campaign(&assets).unwrap();
        if !quick {
            save.party.characters[0].name = "Iris".into();
        }
        save.finish_creation(&assets, quick).unwrap();
        save.clone().start_campaign(&mut w.commands());
        w.flush();
        let actual = slot.read();
        assert_eq!(actual.map_name, save.map_name);
        assert_eq!(actual.party.position, save.party.position);
        assert_eq!(actual.party.ticks(), save.party.ticks());
        assert_eq!(actual.party.gold, 200);
        assert_eq!(actual.party.quest_bits, save.party.quest_bits);
        for (c, expected) in actual.party.characters.iter().zip(&save.party.characters) {
            assert_eq!(c.name, expected.name);
            assert!(c.item_ids().eq(expected.item_ids()));
        }
    }
}
