//! Measure opening and repeated raw member lookup, excluding decoding and rendering.
use openmm_archive::{Archive, LodArchive};
use std::{error::Error, hint::black_box, time::Instant};

fn median(label: &str, mut work: impl FnMut()) {
    work();
    let mut samples = [0; 9];
    for sample in &mut samples {
        let start = Instant::now();
        work();
        *sample = start.elapsed().as_micros();
    }
    samples.sort_unstable();
    println!("{label}  {} µs", samples[4]);
}

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args_os().nth(1).ok_or("Pass a path to a LOD archive")?;
    let archive = LodArchive::open(&path)?;
    let names: Vec<_> = archive
        .list_files()
        .iter()
        .map(|e| e.name.to_ascii_lowercase())
        .collect();
    println!("{} members, median of nine warm samples", names.len());
    median("Open", || {
        black_box(LodArchive::open(&path).unwrap());
    });
    median("Owned x10", || {
        for _ in 0..10 {
            for name in &names {
                black_box(archive.get_file(name).unwrap());
            }
        }
    });
    median("Borrowed x10", || {
        for _ in 0..10 {
            for name in &names {
                black_box(archive.member(name).unwrap());
            }
        }
    });
    Ok(())
}
