//! Extract exact LOD payloads by ordinal, including duplicate names. No game files are modified.
use openmm_data::games::{Game, Installation, decode_member};
use std::{
    error::Error,
    fs,
    io::{BufWriter, Write},
    path::Path,
};

fn safe_name(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || "._-".contains(c) {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn extract(game: Game, parent: &Path) -> Result<(), Box<dyn Error>> {
    let source = Installation::locate(game, &game.root())?;
    let root = parent.join(game.edition().folder);
    fs::create_dir_all(parent)?;
    fs::create_dir(&root).map_err(|e| format!("{}: {e}. Use an empty output location", root.display()))?;
    let maps = source.maps()?;
    let mut summary = Vec::new();
    for file in maps.outdoor_files() {
        let map = maps.load(file)?;
        summary.push(serde_json::json!({
            "name":map.name,
            "file":map.file,
            "models":map.models.len(),
            "triangles":map.models.iter().map(|m|m.indices.len()/3).sum::<usize>(),
            "textures":map.tiles.iter().map(|&tile| &map.textures[tile as usize]).collect::<std::collections::BTreeSet<_>>(),
        }));
    }
    fs::write(root.join("outdoors.json"), serde_json::to_vec_pretty(&summary)?)?;
    drop(maps);
    let mut index = BufWriter::new(fs::File::create(root.join("members.jsonl"))?);
    let mut count = 0;
    for key in source.archives() {
        let archive = source.open(key)?;
        let folder = root.join(format!("{}.lod", safe_name(key)));
        fs::create_dir(&folder)?;
        for (i, (entry, raw)) in archive.members().enumerate() {
            let name = format!("{i:05}-{}", safe_name(&entry.name));
            fs::write(folder.join(&name), raw)?;
            let info = serde_json::json!({
                "archive":key, "layout":format!("{:?}",archive.version),
                "ordinal":i, "name":entry.name, "file":name, "size":raw.len()
            });
            writeln!(index, "{info}")?;
            if let Some((_, ext)) = name.rsplit_once('.')
                && matches!(ext.to_ascii_lowercase().as_str(), "txt" | "odm" | "bin" | "blv")
            {
                let bytes = decode_member(raw).map_err(|e| format!("{key}/{name}: {e}"))?;
                let out = folder.join("decoded");
                fs::create_dir_all(&out)?;
                fs::write(out.join(&name), bytes)?;
            }
            count += 1;
        }
        println!("{} {key} {}", game.edition().folder, archive.members().len());
    }
    index.flush()?;
    println!("{count} members in {}", root.display());
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let choice = args.next().ok_or("usage: extract_game 6|7|8|all [output directory]")?;
    let parent = args.next().unwrap_or_else(|| "data/dump".to_string());
    if args.next().is_some() {
        return Err("unexpected extra argument".into());
    }
    if choice == "all" {
        for game in [Game::Mm6, Game::Mm7, Game::Mm8] {
            extract(game, Path::new(&parent))?;
        }
    } else {
        extract(choice.parse()?, Path::new(&parent))?;
    }
    Ok(())
}

#[test]
fn archive_names_cannot_escape_the_output_folder() {
    assert_eq!(safe_name(r"../a/b\c"), ".._a_b_c");
}
