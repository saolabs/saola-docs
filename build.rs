use std::path::{Path, PathBuf};
use std::{env, fs};

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=database/schema");
    ui_specs();
}

/// Joins the component specs of the installed `saola-ui` into `{"<group>": {"<Name>": <spec>}}` for the `/ui` catalog.
fn ui_specs() {
    let groups: Vec<String> = entries(&saola_ui::library_dir().join("spec/components"))
        .iter()
        .map(|group| {
            let specs: Vec<String> = entries(group)
                .iter()
                .map(|file| member(file, &fs::read_to_string(file).unwrap()))
                .collect();
            member(group, &format!("{{{}}}", specs.join(",")))
        })
        .collect();
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("saola-ui.json");
    fs::write(out, format!("{{{}}}", groups.join(","))).unwrap();
}

fn entries(dir: &Path) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = fs::read_dir(dir).unwrap().map(|entry| entry.unwrap().path()).collect();
    paths.sort();
    paths
}

fn member(path: &Path, json: &str) -> String {
    format!("{:?}: {json}", path.file_stem().unwrap())
}
