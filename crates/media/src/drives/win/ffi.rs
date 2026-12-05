// Win32 calls only; every unsafe block states why its pointers are valid.
#![allow(unsafe_code)]

use std::ffi::c_void;
use std::io;
use std::mem::size_of;

use windows::Win32::Devices::DeviceAndDriverInstallation::{
    DIGCF_DEVICEINTERFACE, DIGCF_PRESENT, HDEVINFO, SP_DEVICE_INTERFACE_DATA,
    SP_DEVICE_INTERFACE_DETAIL_DATA_W, SP_DEVINFO_DATA, SetupDiDestroyDeviceInfoList,
    SetupDiEnumDeviceInterfaces, SetupDiGetClassDevsW, SetupDiGetDeviceInstanceIdW,
    SetupDiGetDeviceInterfaceDetailW,
};
use windows::Win32::Foundation::{CloseHandle, ERROR_NO_MORE_ITEMS, HANDLE};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, FindFirstVolumeW,
    FindNextVolumeW, FindVolumeClose, GetVolumeInformationW, GetVolumeNameForVolumeMountPointW,
    GetVolumePathNameW, GetVolumePathNamesForVolumeNameW, OPEN_EXISTING,
};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Ioctl::{
    DISK_GEOMETRY_EX, GUID_DEVINTERFACE_DISK, IOCTL_DISK_GET_DRIVE_GEOMETRY_EX,
    IOCTL_STORAGE_GET_DEVICE_NUMBER, IOCTL_STORAGE_QUERY_PROPERTY, PropertyStandardQuery,
    STORAGE_DEVICE_NUMBER, STORAGE_PROPERTY_QUERY, StorageDeviceProperty,
};
use windows::Win32::System::SystemInformation::GetWindowsDirectoryW;
use windows::core::PCWSTR;

use super::{Descriptor, RawDisk, RawVolume, parse_descriptor};

fn win_err(error: windows::core::Error) -> io::Error {
    io::Error::other(error)
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

struct Handle(HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: the handle came from CreateFileW and is closed only here.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Opens a device for IOCTLs only. Zero access rights need no elevation.
fn open(path: &[u16]) -> io::Result<Handle> {
    // SAFETY: `path` is NUL-terminated and outlives the call.
    let handle = unsafe {
        CreateFileW(
            PCWSTR(path.as_ptr()),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            None,
        )
    }
    .map_err(win_err)?;
    Ok(Handle(handle))
}

/// Runs an IOCTL whose output is a plain struct of integers.
fn ioctl_into<T: Default>(handle: &Handle, code: u32) -> io::Result<T> {
    let mut out = T::default();
    // SAFETY: `out` is a writable T of the size passed; no input buffer.
    unsafe {
        DeviceIoControl(
            handle.0,
            code,
            None,
            0,
            Some((&mut out as *mut T).cast::<c_void>()),
            size_of::<T>() as u32,
            None,
            None,
        )
    }
    .map_err(win_err)?;
    Ok(out)
}

fn device_number(handle: &Handle) -> io::Result<u32> {
    let number: STORAGE_DEVICE_NUMBER = ioctl_into(handle, IOCTL_STORAGE_GET_DEVICE_NUMBER)?;
    Ok(number.DeviceNumber)
}

fn descriptor(handle: &Handle) -> io::Result<Descriptor> {
    let query = STORAGE_PROPERTY_QUERY {
        PropertyId: StorageDeviceProperty,
        QueryType: PropertyStandardQuery,
        ..Default::default()
    };
    let mut buf = vec![0u8; 1024];
    let mut returned = 0u32;
    // SAFETY: `query` and `buf` are live for the call and sized as passed.
    unsafe {
        DeviceIoControl(
            handle.0,
            IOCTL_STORAGE_QUERY_PROPERTY,
            Some((&query as *const STORAGE_PROPERTY_QUERY).cast::<c_void>()),
            size_of::<STORAGE_PROPERTY_QUERY>() as u32,
            Some(buf.as_mut_ptr().cast::<c_void>()),
            buf.len() as u32,
            Some(&mut returned),
            None,
        )
    }
    .map_err(win_err)?;
    buf.truncate(returned as usize);
    parse_descriptor(&buf)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "short device descriptor"))
}

// IOCTL_DISK_GET_LENGTH_INFO needs read access, which a physical disk only
// grants to administrators; the geometry query works with none.
fn disk_size(handle: &Handle) -> io::Result<u64> {
    let geometry: DISK_GEOMETRY_EX = ioctl_into(handle, IOCTL_DISK_GET_DRIVE_GEOMETRY_EX)?;
    Ok(u64::try_from(geometry.DiskSize).unwrap_or(0))
}

struct DevInfo(HDEVINFO);

impl Drop for DevInfo {
    fn drop(&mut self) {
        // SAFETY: the set came from SetupDiGetClassDevsW and is freed only here.
        let _ = unsafe { SetupDiDestroyDeviceInfoList(self.0) };
    }
}

fn disks() -> io::Result<Vec<RawDisk>> {
    // SAFETY: the GUID is a static; the other arguments are null or flags.
    let set = unsafe {
        SetupDiGetClassDevsW(
            Some(&GUID_DEVINTERFACE_DISK),
            PCWSTR::null(),
            None,
            DIGCF_PRESENT | DIGCF_DEVICEINTERFACE,
        )
    }
    .map_err(win_err)?;
    let set = DevInfo(set);
    let mut disks = Vec::new();
    for index in 0.. {
        let mut interface = SP_DEVICE_INTERFACE_DATA {
            cbSize: size_of::<SP_DEVICE_INTERFACE_DATA>() as u32,
            ..Default::default()
        };
        // SAFETY: `interface` is initialised with its size and outlives the call.
        let found = unsafe {
            SetupDiEnumDeviceInterfaces(set.0, None, &GUID_DEVINTERFACE_DISK, index, &mut interface)
        };
        if let Err(error) = found {
            if error.code() == ERROR_NO_MORE_ITEMS.to_hresult() {
                break;
            }
            return Err(win_err(error));
        }
        // A disk that vanished or refuses a query mid-enumeration is skipped.
        if let Ok(disk) = disk(&set, &interface) {
            disks.push(disk);
        }
    }
    Ok(disks)
}

fn disk(set: &DevInfo, interface: &SP_DEVICE_INTERFACE_DATA) -> io::Result<RawDisk> {
    let mut required = 0u32;
    // SAFETY: a size query with no output buffer; fails with
    // ERROR_INSUFFICIENT_BUFFER after setting `required`.
    let _ = unsafe {
        SetupDiGetDeviceInterfaceDetailW(set.0, interface, None, 0, Some(&mut required), None)
    };
    let header = size_of::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>();
    if (required as usize) < header {
        return Err(io::Error::other("no interface detail"));
    }
    // u32 elements keep the struct's alignment.
    let mut buf = vec![0u32; (required as usize).div_ceil(4)];
    let detail = buf.as_mut_ptr().cast::<SP_DEVICE_INTERFACE_DETAIL_DATA_W>();
    let mut info = SP_DEVINFO_DATA {
        cbSize: size_of::<SP_DEVINFO_DATA>() as u32,
        ..Default::default()
    };
    // SAFETY: `buf` holds at least `required` bytes, aligned for the struct,
    // and cbSize is the fixed header size as the API requires.
    unsafe {
        (*detail).cbSize = header as u32;
        SetupDiGetDeviceInterfaceDetailW(
            set.0,
            interface,
            Some(detail),
            required,
            None,
            Some(&mut info),
        )
    }
    .map_err(win_err)?;
    // DevicePath starts right after cbSize and runs to the end of the buffer.
    let path_units = (required as usize - size_of::<u32>()) / 2;
    // SAFETY: the path lies inside `buf`, which outlives the slice.
    let path: Vec<u16> = unsafe {
        std::slice::from_raw_parts(
            std::ptr::addr_of!((*detail).DevicePath).cast::<u16>(),
            path_units,
        )
    }
    .iter()
    .copied()
    .take_while(|&c| c != 0)
    .chain(std::iter::once(0))
    .collect();

    let mut id = vec![0u16; 512];
    // SAFETY: `info` was filled in above; `id` is a writable buffer.
    unsafe { SetupDiGetDeviceInstanceIdW(set.0, &info, Some(&mut id), None) }.map_err(win_err)?;

    let handle = open(&path)?;
    Ok(RawDisk {
        instance_id: from_wide(&id),
        number: device_number(&handle)?,
        descriptor: descriptor(&handle)?,
        size: disk_size(&handle)?,
    })
}

/// `\\?\Volume{...}\` without the trailing backslash, for CreateFileW.
pub(crate) fn volume_device(name: &str) -> Vec<u16> {
    wide(name.trim_end_matches('\\'))
}

/// Volume names (`\\?\Volume{...}\`) on one physical disk.
pub(crate) fn volume_names(disk_number: u32) -> io::Result<Vec<String>> {
    Ok(volumes()?
        .into_iter()
        .filter(|v| v.disk_number == disk_number)
        .map(|v| v.name)
        .collect())
}

fn volumes() -> io::Result<Vec<RawVolume>> {
    let mut name = vec![0u16; 260];
    // SAFETY: `name` is a writable buffer.
    let find = unsafe { FindFirstVolumeW(&mut name) }.map_err(win_err)?;
    let mut volumes = Vec::new();
    loop {
        if let Some(volume) = volume(&from_wide(&name)) {
            volumes.push(volume);
        }
        // SAFETY: `find` is the live search handle; `name` is writable.
        if unsafe { FindNextVolumeW(find, &mut name) }.is_err() {
            break;
        }
    }
    // SAFETY: `find` came from FindFirstVolumeW and is closed once.
    let _ = unsafe { FindVolumeClose(find) };
    Ok(volumes)
}

fn volume(name: &str) -> Option<RawVolume> {
    // Volumes that span disks have no single device number and are skipped.
    let disk_number = device_number(&open(&volume_device(name)).ok()?).ok()?;
    let wide_name = wide(name);

    let mut label = vec![0u16; 261];
    // SAFETY: `wide_name` is NUL-terminated; `label` is writable.
    let label = match unsafe {
        GetVolumeInformationW(
            PCWSTR(wide_name.as_ptr()),
            Some(&mut label),
            None,
            None,
            None,
            None,
        )
    } {
        Ok(()) => from_wide(&label),
        Err(_) => String::new(),
    };

    let mut paths = vec![0u16; 1024];
    let mut len = 0u32;
    // SAFETY: `wide_name` is NUL-terminated; `paths` and `len` are writable.
    let mount_points = match unsafe {
        GetVolumePathNamesForVolumeNameW(PCWSTR(wide_name.as_ptr()), Some(&mut paths), &mut len)
    } {
        Ok(()) => paths
            .split(|&c| c == 0)
            .take_while(|p| !p.is_empty())
            .map(String::from_utf16_lossy)
            .collect(),
        Err(_) => Vec::new(),
    };
    Some(RawVolume {
        name: name.to_owned(),
        disk_number,
        label,
        mount_points,
    })
}

/// The disk holding the Windows directory. Listing fails without it rather
/// than risk offering the system disk.
fn system_disk() -> io::Result<u32> {
    let mut windir = vec![0u16; 261];
    // SAFETY: `windir` is a writable buffer.
    let len = unsafe { GetWindowsDirectoryW(Some(&mut windir)) } as usize;
    if len == 0 || len >= windir.len() {
        return Err(io::Error::last_os_error());
    }
    let mut root = vec![0u16; 261];
    // SAFETY: `windir` is NUL-terminated; `root` is writable.
    unsafe { GetVolumePathNameW(PCWSTR(windir.as_ptr()), &mut root) }.map_err(win_err)?;
    let mut volume = vec![0u16; 64];
    // SAFETY: `root` is NUL-terminated; `volume` is writable.
    unsafe { GetVolumeNameForVolumeMountPointW(PCWSTR(root.as_ptr()), &mut volume) }
        .map_err(win_err)?;
    device_number(&open(&volume_device(&from_wide(&volume)))?)
}

pub(super) fn query() -> io::Result<(Vec<RawDisk>, Vec<RawVolume>, u32)> {
    Ok((disks()?, volumes()?, system_disk()?))
}
