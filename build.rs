use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();

    println!("cargo:rerun-if-changed=lib");
    println!("cargo:rerun-if-changed=build.rs");

    if target_os == "windows" && target_arch == "x86_64" {
        let lib_dir = Path::new(&manifest_dir).join("lib").join("windows-x64");
        if lib_dir.exists() {
            // Copy DLLs to target/debug, target/release, and plugin root for local development convenience
            let profiles = ["debug", "release"];
            for profile in &profiles {
                let target_dir = Path::new(&manifest_dir).join("target").join(profile);
                let _ = fs::create_dir_all(&target_dir);
                if let Ok(entries) = fs::read_dir(&lib_dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if let Some(ext) = path.extension() {
                            if ext.eq_ignore_ascii_case("dll") {
                                if let Some(file_name) = path.file_name() {
                                    let dest = target_dir.join(file_name);
                                    let _ = fs::copy(&path, &dest);
                                    // Also copy to manifest_dir root for convenience
                                    let root_dest = Path::new(&manifest_dir).join(file_name);
                                    let _ = fs::copy(&path, root_dest);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
