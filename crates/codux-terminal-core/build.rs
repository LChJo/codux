use std::{env, fs, path::PathBuf};

const PIN_TAG: &str = "vt-1.0.2";
const PIN_COMMIT: &str = "573c4a21e02311ae87844af26b6a7a179f82858e";

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-check-cfg=cfg(ghostty_vt_static)");
    if env::var_os("CARGO_FEATURE_GHOSTTY_VT").is_none() {
        return;
    }
    println!("cargo:rerun-if-env-changed=GHOSTTY_VT_INCLUDE_DIR");
    println!("cargo:rerun-if-env-changed=GHOSTTY_VT_MACOS_LIB_DIR");
    let header = env::var_os("GHOSTTY_VT_INCLUDE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("native/include"))
        .join("ghostty/vt/version.h");
    println!("cargo:rerun-if-changed={}", header.display());
    let contents = fs::read_to_string(&header).expect("read pinned Ghostty version.h");
    for (name, expected) in [
        ("GHOSTTY_VT_VERSION_MAJOR", "1"),
        ("GHOSTTY_VT_VERSION_MINOR", "0"),
        ("GHOSTTY_VT_VERSION_PATCH", "2"),
        ("GHOSTTY_VT_VERSION", "\"1.0.2\""),
    ] {
        let actual = contents.lines().find_map(|line| {
            let mut fields = line.split_whitespace();
            (fields.next() == Some("#define") && fields.next() == Some(name))
                .then(|| fields.next())
                .flatten()
        });
        assert_eq!(
            actual,
            Some(expected),
            "Ghostty ABI header mismatch: {name}; expected {PIN_TAG} ({PIN_COMMIT})"
        );
    }
    println!("cargo:rustc-env=CODUX_GHOSTTY_VT_VERSION={}", &PIN_TAG[3..]);
    // The macOS distribution uses the verified XCFramework static archive.
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("macos") {
        if let Some(dir) = env::var_os("GHOSTTY_VT_MACOS_LIB_DIR") {
            let dir = PathBuf::from(dir);
            let archive = dir.join("libghostty-vt.a");
            println!("cargo:rerun-if-changed={}", archive.display());
            if archive.is_file() {
                println!("cargo:rustc-link-search=native={}", dir.display());
                println!("cargo:rustc-link-lib=static=ghostty-vt");
                println!("cargo:rustc-cfg=ghostty_vt_static");
            }
        }
    }
}
