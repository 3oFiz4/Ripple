use std::env;
use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=../src/rbx.dll");
    println!("cargo:rerun-if-changed=../rbx.dll");

    if let Ok(profile) = env::var("PROFILE") {
        if let Ok(manifest_dir) = env::var("CARGO_MANIFEST_DIR") {
            let manifest_path = Path::new(&manifest_dir);
            let target_dir = manifest_path.join("target").join(&profile);
            let candidates = [
                manifest_path.join("..").join("src").join("rbx.dll"),
                manifest_path.join("..").join("rbx.dll"),
            ];
            for src_dll in &candidates {
                if src_dll.exists() {
                    let _ = fs::create_dir_all(&target_dir);
                    let _ = fs::copy(src_dll, target_dir.join("rbx.dll"));
                    let _ = fs::copy(src_dll, target_dir.join("rbx-1.dll"));
                    break;
                }
            }
        }
    }
}
