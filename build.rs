use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn copy_dir_recursive(src: &Path, dst: &Path) {
    if !src.exists() {
        return;
    }
    let _ = fs::create_dir_all(dst);
    if let Ok(entries) = fs::read_dir(src) {
        for entry in entries.flatten() {
            let path = entry.path();
            let target = dst.join(entry.file_name());
            if path.is_dir() {
                copy_dir_recursive(&path, &target);
            } else if path.is_file() {
                let _ = fs::copy(&path, &target);
            }
        }
    }
}

fn find_ultralight_sdk(build_dir: &Path) -> Option<PathBuf> {
    // 1) Rust 1.101+ Cargo layout: target/<profile>/build/ul-next-sys/<hash>/out/ul-sdk
    let nested_root = build_dir.join("ul-next-sys");
    if nested_root.is_dir() {
        if let Ok(hashes) = fs::read_dir(&nested_root) {
            for hash_entry in hashes.flatten() {
                let candidate = hash_entry.path().join("out").join("ul-sdk");
                if candidate.join("bin").is_dir() {
                    return Some(candidate);
                }
            }
        }
    }

    // 2) Classic Cargo layout: target/<profile>/build/ul-next-sys-<hash>/out/ul-sdk
    if let Ok(entries) = fs::read_dir(build_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("ul-next-sys-") {
                let candidate = entry.path().join("out").join("ul-sdk");
                if candidate.join("bin").is_dir() {
                    return Some(candidate);
                }
            }
        }
    }

    None
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    println!("cargo:rerun-if-changed=ui");

    // 1) Embed Windows application icon into velo.exe
    #[cfg(windows)]
    {
        if Path::new("assets/icon.ico").exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/icon.ico");
            res.set("ProductName", "Velo Browser");
            res.set("FileDescription", "Velo - Lightweight Ultralight Web Browser");
            let _ = res.compile();
        }
    }

    // 2) Copy Ultralight runtime DLLs and resources/ next to the compiled executable
    if let Ok(out_dir) = env::var("OUT_DIR") {
        let out_path = PathBuf::from(out_dir);
        let build_dir = out_path
            .ancestors()
            .find(|p| p.file_name().and_then(|n| n.to_str()) == Some("build"))
            .map(Path::to_path_buf);

        if let Some(build_dir) = build_dir {
            if let Some(target_profile_dir) = build_dir.parent() {
                if let Some(sdk_dir) = find_ultralight_sdk(&build_dir) {
                    let bin_dir = sdk_dir.join("bin");
                    if let Ok(entries) = fs::read_dir(&bin_dir) {
                        for entry in entries.flatten() {
                            let path = entry.path();
                            if path.is_file() {
                                if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                                    if ext.eq_ignore_ascii_case("dll") {
                                        let dst = target_profile_dir.join(entry.file_name());
                                        let _ = fs::copy(&path, &dst);
                                    }
                                }
                            }
                        }
                    }

                    // Copy Ultralight resources/ (cacert.pem, icudt67l.dat) next to velo.exe
                    let resources_src = sdk_dir.join("resources");
                    copy_dir_recursive(&resources_src, &target_profile_dir.join("resources"));

                    // Also copy resources/ into project root for `cargo run`
                    if let Ok(manifest_dir) = env::var("CARGO_MANIFEST_DIR") {
                        copy_dir_recursive(
                            &resources_src,
                            &PathBuf::from(manifest_dir).join("resources"),
                        );
                    }
                }
            }
        }
    }
}
