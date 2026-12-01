use std::{env, fs, path::PathBuf};
fn main() {
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join(".agents/skills");
    println!("cargo:rerun-if-changed=.agents/skills");
    let mut items = Vec::new();
    for dir in fs::read_dir(root).unwrap() {
        let path = dir.unwrap().path().join("SKILL.md");
        let name = path.parent().unwrap().file_name().unwrap();
        items.push(format!("({:?},include_str!({:?}))", name, path));
    }
    items.sort();
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("catalog.rs"),
        format!("&[{}]", items.join(",")),
    )
    .unwrap();
}
