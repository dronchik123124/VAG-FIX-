//! `cargo xtask writer`: builds `vagflash-writer.exe` and puts it where the
//! Tauri bundler looks for sidecars (`externalBin` in
//! `app/src-tauri/tauri.writer.conf.json`).

use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result, bail};

#[derive(clap::Args)]
pub struct Args {
    /// Target triple; defaults to the host.
    #[arg(long)]
    target: Option<String>,
    /// Debug build instead of release.
    #[arg(long)]
    debug: bool,
}

pub fn run(args: Args, root: &Path) -> Result<()> {
    let target = match args.target {
        Some(target) => target,
        None => host_triple()?,
    };
    if !target.contains("windows") {
        bail!("vagflash-writer is only bundled for Windows targets, not {target}");
    }
    let mut cargo = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cargo
        .current_dir(root)
        .args([
            "build",
            "-p",
            "vagflash-elevate",
            "--bin",
            "vagflash-writer",
            "--target",
        ])
        .arg(&target);
    if !args.debug {
        cargo.arg("--release");
    }
    if !cargo.status().context("running cargo")?.success() {
        bail!("building vagflash-writer failed");
    }
    let profile = if args.debug { "debug" } else { "release" };
    let built = root
        .join("target")
        .join(&target)
        .join(profile)
        .join("vagflash-writer.exe");
    let dir = root.join("app/src-tauri/binaries");
    std::fs::create_dir_all(&dir)?;
    // Tauri strips the triple when it copies the sidecar next to the app.
    let out = dir.join(format!("vagflash-writer-{target}.exe"));
    std::fs::copy(&built, &out).with_context(|| format!("copying {}", built.display()))?;
    println!("{}", out.display());
    Ok(())
}

fn host_triple() -> Result<String> {
    let output = Command::new("rustc").arg("-vV").output()?;
    String::from_utf8(output.stdout)?
        .lines()
        .find_map(|line| line.strip_prefix("host: ").map(str::to_owned))
        .context("rustc -vV printed no host")
}
