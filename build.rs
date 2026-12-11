use std::path::PathBuf;

fn main() {
    println!("cargo::rerun-if-changed=assets/factory");
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/factory");
    let mut entries: Vec<(String, String, String)> = Vec::new();
    for kind in ["melodies", "presets", "sounds"] {
        let mut files: Vec<PathBuf> = std::fs::read_dir(root.join(kind)).map(|entries| entries.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.extension().and_then(|e| e.to_str()) == Some("json")).collect()).unwrap_or_default();
        files.sort();
        for path in files {
            let name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("?").to_string();
            entries.push((kind.to_string(), name, format!("assets/factory/{kind}/{}.json", path.file_stem().and_then(|s| s.to_str()).unwrap_or("?"))));
        }
    }
    let mut code = String::from("pub const FACTORY_FILES: &[(&str, &str, &str)] = &[\n");
    for (kind, name, rel) in &entries {
        code.push_str(&format!("    (\"{kind}\", \"{name}\", include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/{rel}\"))),\n"));
    }
    code.push_str("];\n");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("factory_data.rs");
    std::fs::write(out, code).unwrap();
}
