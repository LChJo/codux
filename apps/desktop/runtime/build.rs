fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let source = "src/remote/mac_desktop/capture.m";
    println!("cargo:rerun-if-changed={source}");
    cc::Build::new()
        .file(source)
        .flags(["-fobjc-arc", "-fblocks"])
        .compile("codux_mac_desktop");
    for framework in [
        "ApplicationServices",
        "Foundation",
        "ScreenCaptureKit",
        "CoreMedia",
        "CoreVideo",
        "VideoToolbox",
        "CoreGraphics",
    ] {
        println!("cargo:rustc-link-lib=framework={framework}");
    }
}
