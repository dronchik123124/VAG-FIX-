//! Raw write access on macOS without a privileged helper: the user authorizes
//! `/usr/libexec/authopen`, which opens `/dev/rdiskN` and passes the
//! descriptor back over a Unix socket.
// Security framework and socket calls; every unsafe block says why it is sound.
#![allow(unsafe_code)]

use std::ffi::{CString, c_char, c_int, c_void};
use std::fs::File;
use std::io::{self, Write};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixStream;
use std::process::{Command, Stdio};

use vagflash_media::{RawDevice, list_drives};

use crate::job::{Job, JobError, JobReport, Stage, run_on_device, validate};
use crate::mount_guard::MountGuard;

#[repr(C)]
struct AuthorizationItem {
    name: *const c_char,
    value_length: usize,
    value: *mut c_void,
    flags: u32,
}

#[repr(C)]
struct AuthorizationItemSet {
    count: u32,
    items: *mut AuthorizationItem,
}

#[repr(C)]
struct AuthorizationExternalForm {
    bytes: [u8; 32],
}

type AuthorizationRef = *const c_void;

const INTERACTION_ALLOWED: u32 = 1 << 0;
const EXTEND_RIGHTS: u32 = 1 << 1;
const PREAUTHORIZE: u32 = 1 << 4;
const ERR_AUTHORIZATION_SUCCESS: i32 = 0;

#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    fn AuthorizationCreate(
        rights: *const AuthorizationItemSet,
        environment: *const AuthorizationItemSet,
        flags: u32,
        authorization: *mut AuthorizationRef,
    ) -> i32;
    fn AuthorizationMakeExternalForm(
        authorization: AuthorizationRef,
        external: *mut AuthorizationExternalForm,
    ) -> i32;
    fn AuthorizationFree(authorization: AuthorizationRef, flags: u32) -> i32;
}

struct Authorization(AuthorizationRef);

impl Drop for Authorization {
    fn drop(&mut self) {
        // SAFETY: the reference came from AuthorizationCreate and is freed once.
        unsafe { AuthorizationFree(self.0, 0) };
    }
}

/// Asks the user for the right authopen checks before opening `path`
/// read-write. The system shows the password dialog.
fn authorize(path: &str) -> Result<Authorization, JobError> {
    let right = CString::new(format!("sys.openfile.readwrite.{path}"))
        .map_err(|_| JobError::Protocol("device path contains NUL".into()))?;
    let mut item = AuthorizationItem {
        name: right.as_ptr(),
        value_length: 0,
        value: std::ptr::null_mut(),
        flags: 0,
    };
    let rights = AuthorizationItemSet {
        count: 1,
        items: &mut item,
    };
    let mut authorization: AuthorizationRef = std::ptr::null();
    // SAFETY: `rights` points to one live item whose name outlives the call;
    // `authorization` is written on success.
    let status = unsafe {
        AuthorizationCreate(
            &rights,
            std::ptr::null(),
            INTERACTION_ALLOWED | EXTEND_RIGHTS | PREAUTHORIZE,
            &mut authorization,
        )
    };
    if status != ERR_AUTHORIZATION_SUCCESS || authorization.is_null() {
        return Err(JobError::AuthorizationDenied);
    }
    Ok(Authorization(authorization))
}

fn open_with_authopen(path: &str, authorization: &Authorization) -> Result<File, JobError> {
    let mut external = AuthorizationExternalForm { bytes: [0; 32] };
    // SAFETY: `authorization` is live; `external` is a writable 32-byte form.
    if unsafe { AuthorizationMakeExternalForm(authorization.0, &mut external) }
        != ERR_AUTHORIZATION_SUCCESS
    {
        return Err(JobError::AuthorizationDenied);
    }
    let (ours, theirs) = UnixStream::pair()?;
    // The Command is dropped at the end of this block, closing our copy of
    // `theirs`; otherwise a failed authopen would never show up as EOF.
    let mut child = {
        let mut command = Command::new("/usr/libexec/authopen");
        command
            .args(["-stdoutpipe", "-extauth", "-o"])
            .arg(libc::O_RDWR.to_string())
            .arg(path)
            .stdin(Stdio::piped())
            .stdout(Stdio::from(OwnedFd::from(theirs)))
            .stderr(Stdio::null());
        command.spawn()?
    };
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(&external.bytes)?;
    }
    let received = receive_fd(&ours);
    let status = child.wait()?;
    match received? {
        Some(fd) => Ok(File::from(fd)),
        None if status.success() => Err(JobError::Protocol("authopen sent no descriptor".into())),
        None => Err(JobError::AuthorizationDenied),
    }
}

/// Reads one message and returns the descriptor passed with it, or `None`
/// if the other end closed without sending one.
fn receive_fd(socket: &UnixStream) -> io::Result<Option<OwnedFd>> {
    let mut data = [0u8; 64];
    let mut iov = libc::iovec {
        iov_base: data.as_mut_ptr().cast(),
        iov_len: data.len(),
    };
    // u64 elements keep the control buffer aligned for cmsghdr.
    let mut control = [0u64; 8];
    // SAFETY: CMSG_SPACE only computes a size.
    let space = unsafe { libc::CMSG_SPACE(size_of::<c_int>() as u32) } as usize;
    debug_assert!(space <= size_of_val(&control));
    // SAFETY: an all-zero msghdr is valid; the fields set below point to
    // buffers that outlive the recvmsg call.
    let mut message: libc::msghdr = unsafe { std::mem::zeroed() };
    message.msg_iov = &mut iov;
    message.msg_iovlen = 1;
    message.msg_control = control.as_mut_ptr().cast();
    message.msg_controllen = space as _;
    // SAFETY: `message` describes valid, writable buffers.
    let read = unsafe { libc::recvmsg(socket.as_raw_fd(), &mut message, 0) };
    if read < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the CMSG macros walk the control buffer recvmsg filled in,
    // bounded by msg_controllen; the descriptor is read unaligned and then
    // owned by us alone.
    unsafe {
        let mut header = libc::CMSG_FIRSTHDR(&message);
        while !header.is_null() {
            if (*header).cmsg_level == libc::SOL_SOCKET && (*header).cmsg_type == libc::SCM_RIGHTS {
                let fd = std::ptr::read_unaligned(libc::CMSG_DATA(header).cast::<c_int>());
                return Ok(Some(OwnedFd::from_raw_fd(fd)));
            }
            header = libc::CMSG_NXTHDR(&message, header);
        }
    }
    Ok(None)
}

pub(crate) fn run_privileged(
    job: &Job,
    progress: &mut dyn FnMut(Stage, u64, u64),
) -> Result<JobReport, JobError> {
    progress(Stage::Prepare, 0, 1);
    validate(job, &list_drives()?)?;
    let authorization = authorize(&job.target.os_path)?;
    // Registered before the unmount and kept past the eject, so macOS never
    // gets a window to mount the card and write its own files to it.
    let guard = MountGuard::register(&job.target.id)?;
    guard.unmount()?;
    // Drives can be swapped while the password dialog is open.
    validate(job, &list_drives()?)?;
    let file = open_with_authopen(&job.target.os_path, &authorization)?;
    drop(authorization);
    // run_on_device closes the descriptor before returning; eject fails while
    // it is open.
    let mut report = run_on_device(job, RawDevice::from_file(file)?, progress)?;
    progress(Stage::Eject, 0, 1);
    // The data is written and verified by now, so a failed eject is reported
    // rather than turned into a failed job.
    report.ejected = guard.eject().is_ok();
    progress(Stage::Eject, 1, 1);
    Ok(report)
}
