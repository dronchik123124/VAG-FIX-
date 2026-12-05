# Manual drive tests

Automated tests write only to image files. These steps check the parts that need real hardware: drive detection, the privilege prompt, raw writes and the result on the stick. Run them on each supported OS (macOS and Windows) before a release that changes `vagflash-media` or `vagflash-elevate`.

The write steps use the Drives page. VAG Flash has no command-line tool that writes to a real drive, by design.

Starting the app for these tests:

- macOS: `pnpm -C app/ui tauri dev`.
- Windows: build the writer next to the app first, `cargo build -p vagflash-elevate --bin vagflash-writer`, then `pnpm -C app/ui tauri dev`. A bundled build needs `cargo xtask writer` and `pnpm -C app/ui tauri build --config ../src-tauri/tauri.writer.conf.json`; check that `vagflash-writer.exe` is installed next to `VAG Flash.exe`.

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

- The confirmation names the stick's model, size and label. One press of Enter, or one click on "Erase drive", does not start the job; the button asks to be clicked again.
- Repeat once with "Check the real capacity first" ticked: a "Capacity check" stage runs before "Format". A genuine stick passes. If you have a known fake card, it must fail with `fake_capacity` before anything is formatted.

- macOS: the system asks for an administrator password once. Windows: one UAC prompt for "vagflash-writer".
- Progress goes through prepare, format, write and verify (and eject on macOS). The verification report has no missing, mismatched or unexpected entries.
- macOS: the stick does not appear in Finder at any point during the job and is ejected at the end; the job report says `ejected: true`. Re-plugging it mounts it normally.
- macOS: take the ejected stick to another computer (Windows, or a Mac with `ls -la` in Terminal) and list every file including hidden ones. There must be no `._*`, `.DS_Store`, `.Spotlight-V100`, `.fseventsd`, `.Trashes` or `.TemporaryItems`. Do not mount it on the Mac that wrote it first, or that Mac adds them.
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

## 5. Toolbox backup guard

Until the catalog lists real `backup_markers`, this needs a build with a marker added by hand to a toolbox entry, for example `Backup/`.

- On a FAT32 card, create the marker folder with a few files in it.
- Start a format job: it fails with `backup_not_saved`, names the folder, and the card is unchanged.
- Choose a car (or "Not assigned to a car") and "Save backup to computer": a folder appears under `<app data>/backups/<car or unassigned>/<UTC time>/` with `manifest.json` and a `files/` copy. Compare a few files with the card.
- "Format now" runs the job. The backup is listed under "Saved backups" on the Drives page with the car, time, size and file count.
- Edit a file in the saved copy, put the marker back on the card and repeat: the job fails with `backup_copy_mismatch`.
- Windows: open the saved backup folder as the normal user; the files written by the elevated writer must be readable and deletable.

## Recording results

For each run, write down the OS version, the stick model and size, the job type and the result. Report anything unexpected, with the app log, before the next release.
