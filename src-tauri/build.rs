use std::{fs, path::Path};

/// The pages and files shared with the other apps live in the core (`core/web`, the
/// vi-translator-client-core submodule): copied into the window's files (`ui/`, git-ignored there)
/// before Tauri bundles that folder, so the window, the TV and the Live page load the same ones.
fn copy_shared(from: &Path, to: &Path) {
    println!("cargo:rerun-if-changed={}", from.display());
    for entry in fs::read_dir(from).unwrap_or_else(|e| panic!("{}: {e} (git submodule update --init?)", from.display())) {
        let entry = entry.unwrap();
        let (src, dst) = (entry.path(), to.join(entry.file_name()));
        if src.is_dir() {
            fs::create_dir_all(&dst).unwrap();
            copy_shared(&src, &dst);
        } else if fs::read(&src).ok() != fs::read(&dst).ok() {
            fs::copy(&src, &dst).unwrap_or_else(|e| panic!("{} -> {}: {e}", src.display(), dst.display()));
        }
    }
}

fn main() {
    copy_shared(Path::new("../core/web"), Path::new("../ui"));
    // macOS: window capture with ScreenCaptureKit (native/vit_sck.m), linked weakly so the app
    // still opens on a macOS older than 12.3 (it captures the old way there)
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        cc::Build::new().file("native/vit_sck.m").flag("-fobjc-arc").flag("-Wno-unguarded-availability-new").compile("vit_sck");
        println!("cargo:rustc-link-arg=-Wl,-weak_framework,ScreenCaptureKit");
        for f in ["AppKit", "CoreMedia", "CoreVideo", "Foundation"] {
            println!("cargo:rustc-link-lib=framework={f}");
        }
        println!("cargo:rerun-if-changed=native/vit_sck.m");
    }
    tauri_build::build()
}
