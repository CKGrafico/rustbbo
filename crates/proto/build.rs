use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::path::PathBuf;
use std::{env, fs};

use serde::Deserialize;

const VERSIONS: &str = "protocols/versions.json";

#[derive(Deserialize)]
struct Versions {
    hotels: BTreeMap<String, String>,
    protocols: BTreeSet<String>,
}

fn number(major: &str) -> Option<u32> {
    major.parse().ok()
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=protocols");
    let folder = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let versions: Versions = serde_json::from_str(&fs::read_to_string(folder.join(VERSIONS))?)?;
    let oldest = versions.hotels.values().filter_map(|major| number(major)).min();
    let files = versions.protocols.iter().filter(|major| number(major) >= oldest).map(|major| {
        let file = folder.join("protocols").join(format!("{major}.json"));
        format!("({major:?}, include_str!({:?}))", file.display().to_string())
    });
    let files = files.collect::<Vec<_>>().join(", ");
    let hotels: Vec<_> = versions.hotels.iter().map(|hotel| format!("{hotel:?}")).collect();
    let code = format!("const HOTELS: &[(&str, &str)] = &[{}];\nconst PROTOCOLS: &[(&str, &str)] = &[{files}];\n", hotels.join(", "));
    fs::write(PathBuf::from(env::var("OUT_DIR")?).join("protocols.rs"), code)?;
    Ok(())
}
