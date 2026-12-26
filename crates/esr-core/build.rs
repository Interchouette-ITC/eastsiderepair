use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let content = manifest.join("../../content");
    println!("cargo:rerun-if-changed={}", content.display());

    let mut files = Vec::new();
    collect_json(&content, &mut files);
    files.sort();

    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("bundled_content.rs");
    let mut src = String::from("pub static BUNDLED_JSON: &[(&str, &str)] = &[\n");
    for path in &files {
        let rel = path
            .strip_prefix(&content)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        println!("cargo:rerun-if-changed={}", path.display());
        src.push_str(&format!(
            "    ({rel:?}, include_str!({path:?})),\n",
            rel = rel,
            path = path.display()
        ));
    }
    src.push_str("];\n");
    fs::write(out, src).expect("write bundled_content.rs");
}

fn collect_json(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_json(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("json") {
            out.push(path);
        }
    }
}
