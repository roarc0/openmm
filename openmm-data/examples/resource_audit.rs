//! VI archive inventory and coverage from one or more local gameplay traces.
#[path = "resource_audit/loot.rs"]
mod loot;
use openmm_archive::usage::member_key;
use openmm_data::{Assets, EvtFile, evt::GameEvent};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::error::Error;

#[derive(Default)]
struct Evidence {
    tables: BTreeSet<String>,
    loot: BTreeSet<String>,
    events: BTreeSet<String>,
    dispatched: BTreeSet<String>,
}

type Index = BTreeMap<(String, String), Evidence>;

fn references(assets: &Assets, index: &mut Index, trace: &HashSet<String>) -> Result<(), Box<dyn Error>> {
    let data = assets.data();
    let sounds = assets.dsounds().ok_or("missing dsounds.bin")?;
    let actors: HashSet<_> = data
        .monlist
        .monsters
        .iter()
        .flat_map(|m| m.sound_ids)
        .map(u32::from)
        .collect();
    let ambient: HashSet<_> = data.ddeclist.items.iter().map(|d| u32::from(d.sound_id)).collect();
    for sound in &sounds.items {
        let id = sound.sound_id;
        if let Some(name) = sound.name()
            && let Some(row) = index.get_mut(&("audio.snd".into(), name.to_lowercase()))
        {
            row.tables.insert(format!("dsounds/{id}"));
            if id != 0 && actors.contains(&id) {
                row.tables.insert("monster".into());
            }
            if id != 0 && ambient.contains(&id) {
                row.tables.insert("decoration".into());
            }
        }
    }
    for item in data.items_table.iter().flat_map(|table| &table.items) {
        if let Some(row) = index.get_mut(&("icons.lod".into(), item.pic_file.to_lowercase())) {
            row.tables.insert(format!("item/{}", item.id));
        }
    }
    let frames: HashSet<_> = data
        .dsft
        .frames
        .iter()
        .filter_map(|f| f.sprite_name())
        .map(|s| s.to_lowercase())
        .collect();
    for ((archive, name), row) in index.iter_mut() {
        if archive == "sprites.lod" {
            if frames.contains(name) {
                row.tables.insert("dsft".into());
            } else if name
                .strip_suffix(|c| matches!(c, '0'..='7'))
                .is_some_and(|root| frames.contains(root))
            {
                row.tables.insert("possible-direction".into());
            }
        }
    }
    let mut scripts = BTreeSet::from(["global".to_owned()]);
    for (archive, name) in index.keys() {
        if archive == "games.lod"
            && let Some((stem, "odm" | "blv")) = name.rsplit_once('.')
        {
            scripts.insert(stem.to_owned());
        }
    }
    for ((_, name), row) in index.iter_mut() {
        if name.strip_suffix(".evt").is_some_and(|stem| !scripts.contains(stem)) {
            row.tables.insert("no-map".into());
        }
    }
    for script in scripts {
        let evt = EvtFile::parse(assets, &script)?;
        for (id, steps) in evt.events {
            for step in steps {
                let Some(key) = step.event.resource_key() else { continue };
                let target = match &step.event {
                    GameEvent::PlaySound { sound_id } | GameEvent::PlaySoundAt { sound_id, .. } => sounds
                        .get_by_id(*sound_id)
                        .and_then(|s| s.name())
                        .map(|n| ("audio.snd".into(), n.to_lowercase())),
                    GameEvent::SetTexture { texture_name, .. } | GameEvent::SetTextureOutdoors { texture_name, .. } => {
                        Some(("bitmaps.lod".into(), texture_name.to_lowercase()))
                    }
                    GameEvent::SetSprite { sprite_name, .. } => {
                        let lod = assets.lod();
                        lod.billboard_item_by_name(sprite_name).and_then(|(_, item)| {
                            let frame = data.dsft.frames.get(item.sft_index() as usize)?;
                            let names = [item.name()?, frame.sprite_name()?, sprite_name.clone()];
                            ["", "0"]
                                .into_iter()
                                .flat_map(|suffix| names.iter().map(move |n| format!("{n}{suffix}").to_lowercase()))
                                .find(|n| assets.lod_contains("sprites", n))
                                .map(|n| ("sprites.lod".into(), n))
                        })
                    }
                    GameEvent::PlayVideo { name, .. } => {
                        let n = name.to_lowercase();
                        let stem = n.strip_suffix(".smk").or_else(|| n.strip_suffix(".bik")).unwrap_or(&n);
                        index.keys().find(|(a, n)| a.ends_with(".vid") && n == stem).cloned()
                    }
                    _ => None,
                };
                let source = format!("{script}/{id}/{}={key}", step.step);
                if let Some(row) = target.and_then(|t| index.get_mut(&t)) {
                    row.events.insert(source);
                    if trace.contains(&format!("dispatch\t{key}")) {
                        row.dispatched.insert(key);
                    }
                } else {
                    eprintln!("Unresolved {source}");
                }
            }
        }
    }
    Ok(())
}

fn category(archive: &str, name: &str, read: bool) -> &'static str {
    match (archive, name) {
        ("new.lod", _) => "template",
        (_, "pending") | ("audio.snd", "uh-oh" | "uhoh" | "uh_oh") => "debug",
        _ if read => "read",
        _ => "unseen",
    }
}

fn joined(set: &BTreeSet<String>) -> String {
    set.iter().cloned().collect::<Vec<_>>().join(" ")
}

fn main() -> Result<(), Box<dyn Error>> {
    if std::env::var_os("OPENMM_RESOURCE_TRACE").is_some() {
        return Err("Unset OPENMM_RESOURCE_TRACE before inventorying".into());
    }
    let assets = Assets::new(openmm_data::get_data_path())?;
    if assets
        .get_lod("games")
        .is_none_or(|lod| lod.version != openmm_archive::Version::MM6)
    {
        return Err("Expected MM6 Games.lod".into());
    }
    if std::env::args_os().nth(1).is_some_and(|arg| arg == "--loot") {
        loot::Loot::scan(&assets)?.print();
        return Ok(());
    }
    let mut trace = HashSet::new();
    for path in std::env::args_os().skip(1) {
        trace.extend(std::fs::read_to_string(path)?.lines().map(str::to_owned));
    }
    let dirs: BTreeMap<_, _> = assets.directories().collect();
    for required in [
        "icons.lod",
        "games.lod",
        "sprites.lod",
        "bitmaps.lod",
        "audio.snd",
        "new.lod",
        "anims1.vid",
        "anims2.vid",
    ] {
        if !dirs.contains_key(required) {
            return Err(format!("Missing archive {required}").into());
        }
    }
    let mut index = Index::new();
    for (archive, entries) in &dirs {
        for entry in *entries {
            index.entry((archive.clone(), entry.name.to_lowercase())).or_default();
        }
    }
    references(&assets, &mut index, &trace)?;
    loot::Loot::scan(&assets)?.annotate(&assets, &mut index);
    let mut out = csv::WriterBuilder::new()
        .delimiter(b'\t')
        .from_writer(std::io::stdout());
    out.write_record([
        "archive",
        "ordinal",
        "name",
        "bytes",
        "status",
        "tables",
        "evt_sources",
        "dispatched_operands",
        "possible_loot",
    ])?;
    for (archive, entries) in dirs {
        let mut totals = BTreeMap::new();
        for (i, entry) in entries.iter().enumerate() {
            let name = entry.name.to_lowercase();
            let read = trace.contains(&member_key(&archive, i, entry));
            let status = category(&archive, &name, read);
            *totals.entry(status).or_insert(0usize) += 1;
            let evidence = &index[&(archive.clone(), name)];
            out.serialize((
                &archive,
                i,
                &entry.name,
                entry.size,
                status,
                joined(&evidence.tables),
                joined(&evidence.events),
                joined(&evidence.dispatched),
                joined(&evidence.loot),
            ))?;
        }
        eprintln!("{archive} {} {totals:?}", entries.len());
    }
    out.flush()?;
    Ok(())
}

#[test]
fn exclude_only_template_and_exact_debug_names() {
    assert_eq!(category("new.lod", "a", true), "template");
    assert_eq!(category("audio.snd", "uh-oh", false), "debug");
    assert_eq!(category("sprites.lod", "pending", false), "debug");
    assert_eq!(category("bitmaps.lod", "swpend1", false), "unseen");
    assert_eq!(category("audio.snd", "error", true), "read");
}

#[test]
fn visibility_change_does_not_request_a_replacement() {
    let sprite = |name: &str| GameEvent::SetSprite {
        decoration_id: 1,
        visibility: 1,
        sprite_name: name.into(),
    };
    assert_eq!(sprite("0").resource_key(), None);
    assert_eq!(sprite("Flower").resource_key().as_deref(), Some("sprite/flower"));
}
