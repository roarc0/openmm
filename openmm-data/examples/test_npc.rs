/// Inspect the same resolved NPCs used by map spawning.
fn main() {
    let assets = openmm_data::Assets::new(openmm_data::get_data_path()).unwrap();
    let data = assets.data();
    for map in assets
        .files_in("games")
        .unwrap()
        .iter()
        .filter(|m| m.to_ascii_lowercase().ends_with(".odm"))
    {
        let actors = openmm_data::assets::Actors::new(&assets, map, None, data).unwrap();
        println!("=== {map} ===");
        for a in actors.get_npcs() {
            let job = a.profession_id.and_then(|id| data.prof_table.as_ref()?.get(id.into()));
            println!(
                "{} [{}] flag={} {} {} {} {}",
                map,
                a.source_index,
                a.npc_id(),
                if a.is_female { "F" } else { "M" },
                a.name,
                a.portrait_name.as_deref().unwrap_or("-"),
                job.map_or("-", |p| &p.name)
            );
        }
    }
}
