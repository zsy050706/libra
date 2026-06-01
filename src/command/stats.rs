use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use clap::Args;
use crate::utils::output::OutputConfig;

#[derive(Args, Debug)]
pub struct StatsArgs;

pub fn run(_args: StatsArgs, output: &OutputConfig) {
    let mut counter: BTreeMap<String, usize> = BTreeMap::new();
    let ignore = [".libra", "target"];
    if let Err(e) = walk_dir(Path::new("."), &ignore, &mut counter) {
        eprintln!("Error reading directory: {}", e);
        return;
    }
    if output.json_format.is_some() {
        println!("{}", serde_json::to_string_pretty(&counter).unwrap_or_default());
    } else {
        println!("{:<20} {}", "Extension", "Count");
        for (ext, count) in &counter {
            println!("{:<20} {}", ext, count);
        }
    }
}

fn walk_dir(dir: &Path, ignore: &[&str], counter: &mut BTreeMap<String, usize>) -> std::io::Result<()> {
    if let Some(name) = dir.file_name().and_then(|n| n.to_str()) {
        if ignore.contains(&name) {
            return Ok(());
        }
    }
    for entry in fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            walk_dir(&path, ignore, counter)?;
        } else {
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("no_extension")
                .to_string();
            *counter.entry(ext).or_insert(0) += 1;
        }
    }
    Ok(())
}