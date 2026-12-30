//! Regenerates committed templates from the Command Bus (no hand-edited JSON).
use pixia_commands::{
    arena_template, platformer_template, puzzle_template, runner_template, shooter_template,
    topdown_template,
};
use pixia_ir::serialize_project;
use std::path::PathBuf;

fn write_template(name: &str, folder: &str, project: &pixia_ir::Project) {
    let json = serialize_project(project).expect("serialize");
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("templates")
        .join(folder);
    std::fs::create_dir_all(&dir).expect("create templates dir");
    let path = dir.join("project.json");
    std::fs::write(&path, json).expect("write project.json");
    println!("wrote {name}: {}", path.display());
}

fn main() {
    let platformer = platformer_template("Tiny Platformer").expect("platformer template builds");
    write_template("platformer", "platformer", &platformer);
    let topdown = topdown_template("Top-Down Adventure").expect("topdown template builds");
    write_template("topdown", "topdown", &topdown);
    let runner = runner_template("Endless Runner").expect("runner template builds");
    write_template("runner", "runner", &runner);
    let puzzle = puzzle_template("Crate Puzzle").expect("puzzle template builds");
    write_template("puzzle", "puzzle", &puzzle);
    let shooter = shooter_template("Arena Shooter").expect("shooter template builds");
    write_template("shooter", "shooter", &shooter);
    let arena = arena_template("Versus Arena").expect("arena template builds");
    write_template("arena", "arena", &arena);
}
