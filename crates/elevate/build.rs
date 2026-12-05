// Embeds a manifest that makes Windows show the UAC prompt when the app
// starts the writer, so the main app itself never runs elevated.
fn main() {
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if os == "windows" && env == "msvc" {
        println!("cargo:rustc-link-arg-bin=vagflash-writer=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg-bin=vagflash-writer=/MANIFESTUAC:level='requireAdministrator'"
        );
    }
}
