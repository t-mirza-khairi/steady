use std::process::Command;

/// Compiles widget/reload.swift into a static library and links it.
fn link_reload() {
    println!("cargo:rerun-if-changed=widget/reload.swift");
    let out = std::env::var("OUT_DIR").unwrap();
    let arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap().replace("aarch64", "arm64");
    let status = Command::new("xcrun")
        .args(["swiftc", "-O", "-parse-as-library", "-emit-library", "-static", "-module-name", "reload", "-target"])
        .arg(format!("{arch}-apple-macos14.0"))
        .args(["-o", &format!("{out}/libreload.a"), "widget/reload.swift"])
        .status()
        .expect("xcrun tidak ada, pasang Xcode dulu");
    assert!(status.success(), "widget/reload.swift gagal dikompilasi");
    let sdk = Command::new("xcrun").arg("--show-sdk-path").output().unwrap().stdout;
    println!("cargo:rustc-link-search=native={out}");
    println!("cargo:rustc-link-search=native={}/usr/lib/swift", String::from_utf8(sdk).unwrap().trim());
    println!("cargo:rustc-link-lib=static=reload");
}

fn main() {
    link_reload();
    tauri_build::build()
}
