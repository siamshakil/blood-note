//! Embeds the icon in the Windows executable.

fn main() {
    use std::{env, path::PathBuf, process::Command};
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let dll = out.join("blood_session.dll");
    println!("cargo:rerun-if-changed=engine/main.blood");
    println!("cargo:rerun-if-changed=engine/package.blood");
    let status = Command::new("blood")
        .current_dir("engine")
        .args(["build", "engine", "--emit", "cdylib", "-o"])
        .arg(&dll)
        .status()
        .expect("install Blood and add it to PATH");
    assert!(status.success(), "Blood compilation failed");
    println!("cargo:rustc-link-search=native={}", out.display());
    std::fs::copy(
        &dll,
        out.ancestors()
            .find(|p| p.ends_with("build"))
            .unwrap()
            .parent()
            .unwrap()
            .join("blood_session.dll"),
    )
    .expect("close Blood Writer before rebuilding");
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/icon.ico")
            .set("ProductName", "Blood Writer")
            .set("FileDescription", "Blood Writer")
            .compile()
            .expect("could not embed the icon");
    }
}
