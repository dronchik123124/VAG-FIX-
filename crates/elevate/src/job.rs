use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use vagflash_media::{
    BlockDevice, DriveInfo, FormatOptions, Manifest, MediaError, VerifyReport, VolumeIdentity,
    VolumeLabel, check_format, clean_volume, format_fat32, hash_tree, is_target, open_volume,
    plan_partition, plan_tree, verify_volume, write_partition_table, write_tree,
};

/// Everything the writer needs, sent from the app to the privileged side.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Job {
    pub target: Target,
    pub operation: Operation,
    /// The tree to put on the drive.
    pub staging: PathBuf,
    /// What the staging tree held when the user confirmed the job.
    pub manifest: Manifest,
}

/// The drive as the user confirmed it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
    pub id: String,
    pub os_path: String,
    pub size: u64,
    pub model: String,
}

impl Target {
    pub fn of(drive: &DriveInfo) -> Self {
        Self {
            id: drive.id.clone(),
            os_path: drive.os_path.clone(),
            size: drive.size,
            model: drive.model.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum Operation {
    /// New MBR, one FAT32 partition, then the files.
    Format {
        label: String,
        cluster_size: u32,
        volume_id: u32,
    },
    /// Keep the filesystem, delete `remove`, then the files.
    Clean {
        label: String,
        volume_size: u64,
        remove: Vec<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Prepare,
    Format,
    Write,
    Verify,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobReport {
    /// Paths clean mode deleted.
    pub removed: Vec<String>,
    pub verify: VerifyReport,
}

#[derive(Debug, thiserror::Error)]
pub enum JobError {
    #[error("the drive is no longer connected")]
    DriveNotFound,
    #[error("the drive is not a removable USB or SD drive, or holds the system")]
    NotATarget,
    #[error("the drive's {field} changed since it was confirmed")]
    DriveChanged { field: &'static str },
    #[error("the staged files differ from the job manifest")]
    StagingChanged,
    #[error("authorization was refused or cancelled")]
    AuthorizationDenied,
    #[error("{0}")]
    Unmount(String),
    #[error(transparent)]
    Media(#[from] MediaError),
    /// A failure reported by the writer process.
    #[error("{code}: {detail}")]
    Helper { code: String, detail: String },
    #[error("writer protocol: {0}")]
    Protocol(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

impl JobError {
    /// Stable identifier for the UI, which translates `error.<code>`.
    pub fn code(&self) -> String {
        match self {
            JobError::DriveNotFound => "drive_not_found".into(),
            JobError::NotATarget => "drive_not_target".into(),
            JobError::DriveChanged { .. } => "drive_changed".into(),
            JobError::StagingChanged => "staging_changed".into(),
            JobError::AuthorizationDenied => "authorization_denied".into(),
            JobError::Unmount(_) => "unmount_failed".into(),
            JobError::Media(e) => e.code().into(),
            JobError::Helper { code, .. } => code.clone(),
            JobError::Protocol(_) => "writer_protocol".into(),
            JobError::Io(_) => "io".into(),
        }
    }
}

/// Finds the job's drive in a fresh device list and checks it is still the
/// one the user confirmed and still allowed as a target.
pub fn validate<'a>(job: &Job, drives: &'a [DriveInfo]) -> Result<&'a DriveInfo, JobError> {
    let drive = drives
        .iter()
        .find(|d| d.id == job.target.id)
        .ok_or(JobError::DriveNotFound)?;
    if !is_target(drive) {
        return Err(JobError::NotATarget);
    }
    let checks = [
        ("path", drive.os_path == job.target.os_path),
        ("size", drive.size == job.target.size),
        ("model", drive.model == job.target.model),
    ];
    if let Some((field, _)) = checks.iter().find(|(_, same)| !same) {
        return Err(JobError::DriveChanged { field });
    }
    Ok(drive)
}

fn check_manifest(actual: &Manifest, job: &Job) -> Result<(), JobError> {
    if actual.sorted() != job.manifest.sorted() {
        return Err(JobError::StagingChanged);
    }
    Ok(())
}

/// Runs a validated job on an opened device. Every check that can refuse the
/// job runs before the first write.
pub fn run_on_device<D: BlockDevice>(
    job: &Job,
    mut device: D,
    progress: &mut dyn FnMut(Stage, u64, u64),
) -> Result<JobReport, JobError> {
    if device.len() != job.target.size {
        return Err(JobError::DriveChanged { field: "size" });
    }
    progress(Stage::Prepare, 0, 1);
    let plan = plan_tree(&job.staging)?;
    check_manifest(&hash_tree(&plan)?, job)?;
    progress(Stage::Prepare, 1, 1);

    match &job.operation {
        Operation::Format {
            label,
            cluster_size,
            volume_id,
        } => {
            let options = FormatOptions {
                label: VolumeLabel::new(label)?,
                cluster_size: *cluster_size,
                volume_id: *volume_id,
            };
            check_format(
                &plan_partition(device.len(), device.sector_size())?,
                &options,
            )?;

            progress(Stage::Format, 0, 1);
            let partition = write_partition_table(&mut device, volume_id.to_le_bytes())?;
            format_fat32(&mut device, &partition, &options)?;
            progress(Stage::Format, 1, 1);

            let volume = open_volume(&mut device, &partition)?;
            let written = write_tree(&volume, &plan, |done, total| {
                progress(Stage::Write, done, total)
            })?;
            let verify = verify_volume(&volume, &job.manifest, |done, total| {
                progress(Stage::Verify, done, total)
            })?;
            volume.unmount().map_err(MediaError::from)?;
            check_manifest(&written, job)?;
            Ok(JobReport {
                removed: Vec::new(),
                verify,
            })
        }
        Operation::Clean {
            label,
            volume_size,
            remove,
        } => {
            let expected = VolumeIdentity {
                label: label.clone(),
                size: *volume_size,
            };
            let report = clean_volume(&mut device, &expected, remove, &plan, |stage, d, t| {
                let stage = match stage {
                    vagflash_media::CleanStage::Write => Stage::Write,
                    vagflash_media::CleanStage::Verify => Stage::Verify,
                };
                progress(stage, d, t)
            })?;
            check_manifest(&report.manifest, job)?;
            Ok(JobReport {
                removed: report.removed,
                verify: report.verify,
            })
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use vagflash_media::Bus;

    pub(crate) fn stick() -> DriveInfo {
        DriveInfo {
            id: "disk4".into(),
            os_path: "/dev/rdisk4".into(),
            model: "SanDisk Ultra".into(),
            vendor: None,
            size: 31_037_849_600,
            bus: Bus::Usb,
            removable: true,
            internal: false,
            is_system: false,
            label: Some("OLD".into()),
            mount_points: vec!["/Volumes/OLD".into()],
        }
    }

    fn job_for(drive: &DriveInfo) -> Job {
        Job {
            target: Target::of(drive),
            operation: Operation::Format {
                label: "VAGFLASH_FW".into(),
                cluster_size: 32 * 1024,
                volume_id: 1,
            },
            staging: PathBuf::from("/nonexistent"),
            manifest: Manifest::default(),
        }
    }

    #[test]
    fn the_confirmed_drive_passes() {
        let drives = [stick()];
        let drive = validate(&job_for(&stick()), &drives).unwrap();
        assert_eq!(drive.id, "disk4");
    }

    #[test]
    fn changed_drives_are_refused() {
        let job = job_for(&stick());
        let cases: [(DriveInfo, &str); 3] = [
            (
                DriveInfo {
                    size: 15_518_924_800,
                    ..stick()
                },
                "size",
            ),
            (
                DriveInfo {
                    model: "Kingston DataTraveler".into(),
                    ..stick()
                },
                "model",
            ),
            (
                DriveInfo {
                    os_path: "/dev/rdisk5".into(),
                    ..stick()
                },
                "path",
            ),
        ];
        for (drive, expected) in cases {
            match validate(&job, &[drive]) {
                Err(JobError::DriveChanged { field }) => assert_eq!(field, expected),
                other => panic!("{expected}: {other:?}"),
            }
        }
    }

    #[test]
    fn a_different_or_missing_id_is_refused() {
        let job = job_for(&stick());
        let other = DriveInfo {
            id: "disk5".into(),
            ..stick()
        };
        assert!(matches!(
            validate(&job, &[other]),
            Err(JobError::DriveNotFound)
        ));
        assert!(matches!(validate(&job, &[]), Err(JobError::DriveNotFound)));
    }

    #[test]
    fn drives_that_are_no_longer_targets_are_refused() {
        let job = job_for(&stick());
        let cases = [
            DriveInfo {
                removable: false,
                ..stick()
            },
            DriveInfo {
                is_system: true,
                ..stick()
            },
            DriveInfo {
                internal: true,
                ..stick()
            },
            DriveInfo {
                bus: Bus::Sata,
                ..stick()
            },
        ];
        for drive in cases {
            assert!(
                matches!(
                    validate(&job, std::slice::from_ref(&drive)),
                    Err(JobError::NotATarget)
                ),
                "{drive:?}"
            );
        }
    }

    #[test]
    fn job_json_round_trips() {
        let job = Job {
            operation: Operation::Clean {
                label: "VW_MAP".into(),
                volume_size: 7_947_157_504,
                remove: vec!["Navigation".into()],
            },
            ..job_for(&stick())
        };
        let json = serde_json::to_string(&job).unwrap();
        assert!(json.contains(r#""mode":"clean""#), "{json}");
        assert_eq!(serde_json::from_str::<Job>(&json).unwrap(), job);
    }
}
