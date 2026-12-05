# Manual drive tests

Automated tests write only to image files. These steps check the parts that need real hardware: drive detection, the privilege prompt, raw writes and the result on the stick. Run them on each supported OS (macOS and Windows) before a release that changes `vagflash-media` or `vagflash-elevate`.

The write steps need the Drives page (M2.12). VAG Flash has no command-line tool that writes to a real drive, by design.

## Preparation

- Use a spare USB stick and a spare SD card. Everything on them is erased.
- Unplug every other external disk, including backup drives, so a mistake cannot reach them.
- Note the stick's model and size as the OS shows them (Disk Utility on macOS, Disk Management on Windows).

## 1. Detection

```
cargo run -p vagflash-media --example list_drives -- --watch
```

This only reads. Expected:

- With nothing inserted, no line is marked `TARGET`. The internal disk is listed as `system=true`.
- Insert the stick: within two seconds a `targets:` line names it, with the model and size noted above.
- Insert the SD card (built-in slot or USB reader): it is added to the targets.
- Remove both: the target list becomes empty.
- An external USB hard disk or SSD, if one is plugged in for this step only, is not a target.

## 2. Format job

In the app, open Drives, select the stick, choose "Format as FAT32" and confirm.

- macOS: the system asks for an administrator password once. Windows: one UAC prompt for "vagflash-writer".
- Progress goes through prepare, format, write and verify. The verification report has no missing, mismatched or unexpected entries.
- Afterwards the OS shows one FAT32 volume with the job's label.
- macOS: `diskutil info /dev/diskN` shows partition scheme "FDisk_partition_scheme" and one "DOS_FAT_32" partition. Unmount it, then `sudo fsck_msdos -n /dev/rdiskNs1` reports no errors.
- Windows: `chkdsk X:` (read-only, no `/f`) reports no problems. Disk Management shows one primary partition starting at 1 MiB.

## 3. Refusals

Each of these must end with an error and leave the drive as it was:

- Cancel the password or UAC prompt: error `authorization_denied`.
- Start a job, and while the prompt is open, unplug the stick: `drive_not_found`.
- Same, but swap in a different stick: `drive_changed` or `drive_not_found`.
- Windows: open a file on the stick in another program before starting. The job should still lock and dismount the volume. If the lock fails, the job fails with an I/O error and writes nothing.

## 4. Clean job

Put a file of your own on a FAT32 card, for example `Personal/notes.txt`. Run a clean job that replaces another folder.

- Your file is still there afterwards with the same content.
- The verification report lists no missing or mismatched entries.

## Recording results

For each run, write down the OS version, the stick model and size, the job type and the result. Report anything unexpected, with the app log, before the next release.
