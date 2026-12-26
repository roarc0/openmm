use openmm_data::assets::{Actors, ddm::Ddm};
use serde_json::json;

/// Dump New Sorpigal using the same actor resolution as the game.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let assets = openmm_data::Assets::new(openmm_data::get_data_path())?;
    let data = assets.data();
    let map = "oute3.odm";
    let ddm = Ddm::load(&assets, map)?;
    let actors = Actors::from_raw_actors(&assets, map, &ddm.actors, None, data)?;
    let entries: Vec<_> = actors
        .get_actors()
        .iter()
        .map(|actor| {
            let raw = &ddm.actors[actor.source_index];
            let internal_name = data.monlist.get(raw.monlist_id as usize).map(|m| &m.internal_name);
            let (kind, note) = if actor.is_peasant {
                (
                    if actor.is_female {
                        "peasant_female"
                    } else {
                        "peasant_male"
                    },
                    "street actor, sex from dmonlist",
                )
            } else if actor.is_npc() {
                ("quest", "npcdata.txt index")
            } else {
                ("monster", "none (monster)")
            };
            json!({
                "index":actor.source_index,"ddm_name":raw.name,"monlist_id":raw.monlist_id,
                "internal_name":internal_name,"npc_id":raw.npc_id,"npc_id_note":note,"type":kind,
                "display_name":actor.name,"portrait":actor.portrait_name.as_deref().unwrap_or("none"),
                "profession_id":actor.profession_id,"position":actor.position
            })
        })
        .collect();
    let dump = json!({"map":map,"actor_count":entries.len(),"actors":entries});
    std::fs::write("data/dump/npc2.json", serde_json::to_vec_pretty(&dump)?)?;
    Ok(())
}
