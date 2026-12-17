// SPDX-License-Identifier: GPL-3.0-or-later
//! The icon table (`assets::ICONS`): every SVG in assets/icons, by its file's name.

use std::fmt::Write as _;
use std::path::Path;

fn main() {
    let dir = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/icons");
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            (path.extension()? == "svg").then(|| path.file_stem()?.to_str().map(str::to_owned))?
        })
        .collect();
    names.sort();
    let mut table = String::from("&[\n");
    for name in names {
        let file = dir.join(format!("{name}.svg"));
        writeln!(table, "    ({name:?}, include_str!({:?})),", file.display().to_string()).unwrap();
    }
    table.push(']');
    let out = Path::new(&std::env::var("OUT_DIR").unwrap()).join("icons.rs");
    std::fs::write(out, table).unwrap();
}
