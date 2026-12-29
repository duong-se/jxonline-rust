//! Game data in `data/` is not in git. Tell `jx-simbot` tests when `data/simbot/config.example.json` is absent.

use std::path::Path;

fn main() {
    let example = Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap())
        .join("../../data/simbot/config.example.json");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-check-cfg=cfg(no_simbot_data)");
    println!("cargo:rerun-if-changed={}", example.display());
    if !example.is_file() {
        println!("cargo:rustc-cfg=no_simbot_data");
    }
}
