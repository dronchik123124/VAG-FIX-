//! Finding the drives a job may write to.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::thread::JoinHandle;
use std::time::Duration;

use crate::error::MediaError;

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
mod macos;
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) mod win;

pub const POLL_INTERVAL: Duration = Duration::from_millis(1500);

/// A whole physical disk as the operating system describes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveInfo {
    /// The BSD name on macOS (`disk4`), the device instance id on Windows.
    /// Stays the same while the drive remains plugged in.
    pub id: String,
    /// The path to open for raw access.
    pub os_path: String,
    pub model: String,
    /// `None` on macOS, which reports vendor and model as one name.
    pub vendor: Option<String>,
    pub size: u64,
    pub bus: Bus,
    /// The OS reports removable media.
    pub removable: bool,
    /// Built into the computer.
    pub internal: bool,
    /// Holds the running system or its boot volume.
    pub is_system: bool,
    pub label: Option<String>,
    pub mount_points: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bus {
    Usb,
    Sd,
    Sata,
    Ata,
    Nvme,
    Pcie,
    Scsi,
    Sas,
    Thunderbolt,
    FireWire,
    Virtual,
    Other,
}

/// Whether a job may offer this drive as a target: removable USB or SD
/// media that is neither built in nor holding the system.
pub fn is_target(drive: &DriveInfo) -> bool {
    let bus_ok = match drive.bus {
        Bus::Usb => !drive.internal,
        // Built-in SD slots report themselves as internal; the card in them
        // is still removable media.
        Bus::Sd => true,
        _ => false,
    };
    bus_ok && drive.removable && !drive.is_system && drive.size > 0
}

/// All drives the OS reports, targets or not.
pub fn list_drives() -> Result<Vec<DriveInfo>, MediaError> {
    #[cfg(target_os = "macos")]
    return macos::list();
    #[cfg(windows)]
    return win::list();
    #[cfg(not(any(target_os = "macos", windows)))]
    return Err(MediaError::Io(std::io::Error::from(
        std::io::ErrorKind::Unsupported,
    )));
}

/// The drives a job may write to, sorted by id.
pub fn list_targets() -> Result<Vec<DriveInfo>, MediaError> {
    let mut targets: Vec<DriveInfo> = list_drives()?.into_iter().filter(is_target).collect();
    targets.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(targets)
}

/// Polls for target drives on a background thread and reports the list
/// whenever it changes, and the first result right away. A failed poll is
/// reported once until polling works again. Stops when dropped.
pub struct DriveWatcher {
    stop: Option<mpsc::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

pub type DrivesResult = Result<Vec<DriveInfo>, MediaError>;

impl DriveWatcher {
    pub fn start(on_change: impl FnMut(DrivesResult) + Send + 'static) -> Self {
        Self::with_lister(POLL_INTERVAL, list_targets, on_change)
    }

    fn with_lister(
        interval: Duration,
        mut list: impl FnMut() -> DrivesResult + Send + 'static,
        mut on_change: impl FnMut(DrivesResult) + Send + 'static,
    ) -> Self {
        let (stop, stopped) = mpsc::channel::<()>();
        let thread = std::thread::spawn(move || {
            // None until the first poll; Some(None) after a failed one.
            let mut last: Option<Option<Vec<DriveInfo>>> = None;
            loop {
                let result = list();
                let current = result.as_ref().ok().cloned();
                if last.as_ref() != Some(&current) {
                    last = Some(current);
                    on_change(result);
                }
                match stopped.recv_timeout(interval) {
                    Err(RecvTimeoutError::Timeout) => {}
                    _ => break,
                }
            }
        });
        Self {
            stop: Some(stop),
            thread: Some(thread),
        }
    }
}

impl Drop for DriveWatcher {
    fn drop(&mut self) {
        drop(self.stop.take());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    pub(crate) fn drive(id: &str, bus: Bus) -> DriveInfo {
        DriveInfo {
            id: id.into(),
            os_path: format!("/dev/r{id}"),
            model: "Model".into(),
            vendor: None,
            size: 16_000_000_000,
            bus,
            removable: true,
            internal: false,
            is_system: false,
            label: None,
            mount_points: Vec::new(),
        }
    }

    #[test]
    fn filter_rules() {
        assert!(is_target(&drive("usb", Bus::Usb)));
        assert!(is_target(&DriveInfo {
            internal: true,
            ..drive("built-in sd slot", Bus::Sd)
        }));
        assert!(!is_target(&DriveInfo {
            internal: true,
            ..drive("internal usb", Bus::Usb)
        }));
        assert!(!is_target(&DriveInfo {
            removable: false,
            ..drive("usb hard disk", Bus::Usb)
        }));
        assert!(!is_target(&DriveInfo {
            is_system: true,
            ..drive("system on usb", Bus::Usb)
        }));
        assert!(!is_target(&DriveInfo {
            size: 0,
            ..drive("empty reader", Bus::Sd)
        }));
        for bus in [
            Bus::Sata,
            Bus::Ata,
            Bus::Nvme,
            Bus::Pcie,
            Bus::Scsi,
            Bus::Sas,
            Bus::Thunderbolt,
            Bus::FireWire,
            Bus::Virtual,
            Bus::Other,
        ] {
            assert!(!is_target(&drive("other bus", bus)), "{bus:?}");
        }
    }

    #[test]
    fn watcher_reports_changes_only() {
        let polls: Vec<DrivesResult> = vec![
            Ok(vec![]),
            Ok(vec![]),
            Ok(vec![drive("disk4", Bus::Usb)]),
            Ok(vec![drive("disk4", Bus::Usb)]),
            Err(MediaError::NoPartition),
            Err(MediaError::NoPartition),
            Ok(vec![drive("disk4", Bus::Usb)]),
            Ok(vec![]),
        ];
        let mut polls = polls.into_iter();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (done, finished) = mpsc::channel();
        let sink = Arc::clone(&seen);
        let watcher = DriveWatcher::with_lister(
            Duration::from_millis(1),
            move || {
                let next = polls.next();
                if polls.len() == 0 {
                    let _ = done.send(());
                }
                next.unwrap_or(Ok(vec![]))
            },
            move |result| {
                let ids = result.map(|d| d.into_iter().map(|d| d.id).collect::<Vec<_>>());
                sink.lock().unwrap().push(ids.map_err(|_| ()));
            },
        );
        finished.recv_timeout(Duration::from_secs(10)).unwrap();
        drop(watcher);
        let seen = seen.lock().unwrap();
        let disk4 = || Ok(vec!["disk4".to_owned()]);
        assert_eq!(*seen, [Ok(vec![]), disk4(), Err(()), disk4(), Ok(vec![])]);
    }
}
