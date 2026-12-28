fn main() {
    for icon in [
        "icons/32x32.png",
        "icons/128x128.png",
        "icons/128x128@2x.png",
        "icons/icon.ico",
        "icons/file-association.ico",
        "icons/tray-32.rgba",
    ] {
        println!("cargo:rerun-if-changed={icon}");
    }
    tauri_build::build()
}
