use std::fs;
use std::path::Path;
use serde::Deserialize;

#[derive(Deserialize)]
struct FileEntry {
    path: String,
    content: String,
}

#[derive(Deserialize)]
struct Project {
    filesystem: Vec<FileEntry>,
}

fn main() {
    let json = fs::read_to_string("project.json")
        .expect("Cannot read project.json");

    let project: Project =
        serde_json::from_str(&json).expect("Invalid JSON");

    for file in project.filesystem {
        let path = Path::new(&file.path);

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }

        fs::write(path, file.content).unwrap();

        println!("Created {}", path.display());
    }

    println!("Project generated.");
}