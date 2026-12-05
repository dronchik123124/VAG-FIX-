//! The elevated half of a Windows write job. Started by the app through the
//! UAC prompt as `vagflash-writer.exe --pipe <name>`; exits when the job ends.

use std::process::ExitCode;

#[cfg(windows)]
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let [_, flag, name] = args.as_slice() else {
        return ExitCode::FAILURE;
    };
    if flag != "--pipe" {
        return ExitCode::FAILURE;
    }
    match vagflash_elevate::writer_main(name) {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

#[cfg(not(windows))]
fn main() -> ExitCode {
    eprintln!("vagflash-writer is only used on Windows");
    ExitCode::FAILURE
}
