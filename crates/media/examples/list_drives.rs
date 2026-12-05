//! Prints the drives the OS reports and marks the ones a job may write to.
//! Read-only. `--watch` keeps printing the target list whenever it changes.
//!
//!     cargo run -p vagflash-media --example list_drives [-- --watch]

use vagflash_media::{DriveWatcher, is_target, list_drives};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    for drive in list_drives()? {
        let mark = if is_target(&drive) {
            "TARGET"
        } else {
            "skip  "
        };
        println!(
            "{mark} {:<10} {:>8.1} GB  {:?}  removable={} internal={} system={}  {} {:?} {:?}",
            drive.os_path,
            drive.size as f64 / 1e9,
            drive.bus,
            drive.removable,
            drive.internal,
            drive.is_system,
            drive.model,
            drive.label.unwrap_or_default(),
            drive.mount_points,
        );
    }
    if std::env::args().any(|a| a == "--watch") {
        println!("\nWatching for changes, Ctrl+C to stop.");
        let _watcher = DriveWatcher::start(|result| match result {
            Ok(targets) => {
                let names: Vec<String> = targets
                    .iter()
                    .map(|d| format!("{} ({})", d.os_path, d.model))
                    .collect();
                println!("targets: {names:?}");
            }
            Err(error) => println!("error: {error}"),
        });
        std::thread::park();
    }
    Ok(())
}
