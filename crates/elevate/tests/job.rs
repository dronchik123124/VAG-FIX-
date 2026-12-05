//! Full jobs against image files through the writer's own code path: the job
//! goes over the JSON protocol, is validated against a drive list, the
//! "device" is opened and written, and the result comes back as messages.
// allow-unwrap-in-tests does not cover helper functions in integration tests.
#![allow(clippy::unwrap_used)]

use std::io::Cursor;
use std::path::{Path, PathBuf};

use vagflash_elevate::{
    Job, JobError, JobReport, Operation, Stage, Target, receive, send_job, serve,
};
use vagflash_media::{
    BlockDevice, Bus, DriveInfo, ImageFile, Manifest, hash_tree, open_volume, plan_tree,
    read_partition,
};

const MIB: u64 = 1 << 20;
const SIZE: u64 = 512 * MIB;

fn put(root: &Path, path: &str, data: &[u8]) {
    let full = root.join(path);
    std::fs::create_dir_all(full.parent().unwrap()).unwrap();
    std::fs::write(full, data).unwrap();
}

fn manifest(staging: &Path) -> Manifest {
    hash_tree(&plan_tree(staging).unwrap()).unwrap()
}

fn drive(image: &Path) -> DriveInfo {
    DriveInfo {
        id: "image0".into(),
        os_path: image.to_string_lossy().into_owned(),
        model: "Test Image".into(),
        vendor: None,
        size: SIZE,
        bus: Bus::Usb,
        removable: true,
        internal: false,
        is_system: false,
        label: None,
        mount_points: Vec::new(),
    }
}

fn format_job(image: &Path, staging: &Path) -> Job {
    Job {
        target: Target::of(&drive(image)),
        operation: Operation::Format {
            label: "VAGFLASH_TB".into(),
            cluster_size: 4096,
            volume_id: 0x5EED,
        },
        staging: staging.to_owned(),
        manifest: manifest(staging),
    }
}

/// Sends the job to `serve` as the app would and reads its answer back.
fn run(job: &Job, drives: Vec<DriveInfo>) -> (Result<JobReport, JobError>, Vec<Stage>) {
    let mut request = Vec::new();
    send_job(&mut request, job).unwrap();
    let mut response = Vec::new();
    serve(
        Cursor::new(request),
        &mut response,
        move || Ok(drives),
        |job: &Job| Ok(ImageFile::open(Path::new(&job.target.os_path), 512)?),
    )
    .unwrap();
    let mut stages = Vec::new();
    let result = receive(Cursor::new(response), &mut |stage, _, _| {
        if stages.last() != Some(&stage) {
            stages.push(stage);
        }
    });
    (result, stages)
}

fn setup() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let image = dir.path().join("stick.img");
    ImageFile::create(&image, SIZE, 512).unwrap();
    let staging = dir.path().join("staging");
    put(&staging, "metainfo2.txt", b"[common]\n");
    put(&staging, "Toolbox/scripts/run.sh", b"#!/bin/sh\n");
    put(&staging, "Toolbox/data.bin", &[0x5A; 200_000]);
    (dir, image, staging)
}

fn files(image: &Path) -> Vec<String> {
    let mut device = ImageFile::open(image, 512).unwrap();
    let partition = read_partition(&mut device).unwrap();
    let volume = open_volume(&mut device, &partition).unwrap();
    let mut names = Vec::new();
    let mut dirs = vec![(volume.root_dir(), String::new())];
    while let Some((dir, prefix)) = dirs.pop() {
        for entry in dir.iter() {
            let entry = entry.unwrap();
            let name = entry.file_name();
            if name == "." || name == ".." {
                continue;
            }
            let path = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            if entry.is_dir() {
                dirs.push((entry.to_dir(), path.clone()));
            }
            names.push(path);
        }
    }
    names.sort();
    names
}

fn first_mib_is_zero(image: &Path) -> bool {
    let mut device = ImageFile::open(image, 512).unwrap();
    let mut buf = vec![0u8; MIB as usize];
    device.read_at(0, &mut buf).unwrap();
    buf.iter().all(|&b| b == 0)
}

#[test]
fn format_job_writes_and_verifies() {
    let (_dir, image, staging) = setup();
    let job = format_job(&image, &staging);
    let (result, stages) = run(&job, vec![drive(&image)]);
    let report = result.unwrap();
    assert!(report.verify.is_clean(), "{:?}", report.verify);
    assert_eq!(
        stages,
        [Stage::Prepare, Stage::Format, Stage::Write, Stage::Verify]
    );
    assert_eq!(
        files(&image),
        [
            "Toolbox",
            "Toolbox/data.bin",
            "Toolbox/scripts",
            "Toolbox/scripts/run.sh",
            "metainfo2.txt"
        ]
    );
}

#[test]
fn clean_job_keeps_other_files() {
    let (_dir, image, staging) = setup();
    run(&format_job(&image, &staging), vec![drive(&image)])
        .0
        .unwrap();

    let next = image.parent().unwrap().join("next");
    put(&next, "Toolbox/data.bin", b"new data");
    let partition = read_partition(&mut ImageFile::open(&image, 512).unwrap()).unwrap();
    let job = Job {
        operation: Operation::Clean {
            label: "VAGFLASH_TB".into(),
            volume_size: partition.len(),
            remove: vec!["Toolbox/data.bin".into()],
        },
        staging: next.clone(),
        manifest: manifest(&next),
        ..format_job(&image, &staging)
    };
    let report = run(&job, vec![drive(&image)]).0.unwrap();
    assert_eq!(report.removed, ["Toolbox/data.bin"]);
    assert!(report.verify.is_clean(), "{:?}", report.verify);
    assert_eq!(files(&image).len(), 5);
}

#[test]
fn a_changed_drive_is_refused_before_writing() {
    let (_dir, image, staging) = setup();
    let job = format_job(&image, &staging);
    let swapped = DriveInfo {
        model: "Other Stick".into(),
        ..drive(&image)
    };
    let err = run(&job, vec![swapped]).0.unwrap_err();
    assert_eq!(err.code(), "drive_changed");
    let removable_no_more = DriveInfo {
        removable: false,
        ..drive(&image)
    };
    let err = run(&job, vec![removable_no_more]).0.unwrap_err();
    assert_eq!(err.code(), "drive_not_target");
    let err = run(&job, vec![]).0.unwrap_err();
    assert_eq!(err.code(), "drive_not_found");
    assert!(first_mib_is_zero(&image));
}

#[test]
fn a_device_of_another_size_is_refused_before_writing() {
    let (_dir, image, staging) = setup();
    let mut job = format_job(&image, &staging);
    job.target.size = SIZE + MIB;
    let listed = DriveInfo {
        size: SIZE + MIB,
        ..drive(&image)
    };
    let err = run(&job, vec![listed]).0.unwrap_err();
    assert_eq!(err.code(), "drive_changed");
    assert!(first_mib_is_zero(&image));
}

#[test]
fn changed_staging_is_refused_before_writing() {
    let (_dir, image, staging) = setup();
    let job = format_job(&image, &staging);
    put(&staging, "metainfo2.txt", b"[common]\ntampered\n");
    let err = run(&job, vec![drive(&image)]).0.unwrap_err();
    assert_eq!(err.code(), "staging_changed");
    assert!(first_mib_is_zero(&image));
}

#[test]
fn bad_format_options_are_refused_before_writing() {
    let (_dir, image, staging) = setup();
    for operation in [
        Operation::Format {
            label: "lowercase".into(),
            cluster_size: 4096,
            volume_id: 1,
        },
        // 32 KiB clusters need a volume over 2 GiB.
        Operation::Format {
            label: "VAGFLASH".into(),
            cluster_size: 32 * 1024,
            volume_id: 1,
        },
    ] {
        let job = Job {
            operation,
            ..format_job(&image, &staging)
        };
        let err = run(&job, vec![drive(&image)]).0.unwrap_err();
        assert!(
            ["invalid_label", "volume_too_small"].contains(&err.code().as_str()),
            "{err}"
        );
    }
    assert!(first_mib_is_zero(&image));
}

#[test]
fn a_garbled_job_is_answered_with_a_failure() {
    let mut response = Vec::new();
    serve(
        Cursor::new(b"not json\n".to_vec()),
        &mut response,
        || Ok(Vec::new()),
        |_: &Job| -> Result<ImageFile, JobError> { unreachable!() },
    )
    .unwrap();
    let err = receive(Cursor::new(response), &mut |_, _, _| {}).unwrap_err();
    assert_eq!(err.code(), "writer_protocol");
}
