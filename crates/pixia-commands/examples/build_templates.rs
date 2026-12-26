//! Regenerates committed templates from the Command Bus (no hand-edited JSON).
use pixia_commands::platformer_template;
use pixia_ir::serialize_project;
use std::path::PathBuf;

fn main() {
    let project = platformer_template("Tiny Platformer").expect("template builds");
    let json = serialize_project(&project).expect("serialize");
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../templates/platformer");
    std::fs::create_dir_all(&dir).expect("create templates dir");
    let path = dir.join("project.json");
    std::fs::write(&path, json).expect("write project.json");
    println!("wrote {}", path.display());
}
