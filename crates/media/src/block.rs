use std::fs::{File, OpenOptions};
use std::io;
use std::path::Path;

/// A device addressed in whole sectors.
///
/// `read_at` and `write_at` only accept offsets and lengths that are multiples of
/// [`sector_size`](Self::sector_size) and lie inside the device, the way raw devices
/// on Windows and macOS do. Use [`Aligned`](crate::Aligned) for arbitrary I/O.
pub trait BlockDevice {
    fn sector_size(&self) -> u32;
    fn len(&self) -> u64;
    fn read_at(&mut self, offset: u64, buf: &mut [u8]) -> io::Result<()>;
    fn write_at(&mut self, offset: u64, buf: &[u8]) -> io::Result<()>;
    fn flush(&mut self) -> io::Result<()>;

    fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<D: BlockDevice + ?Sized> BlockDevice for &mut D {
    fn sector_size(&self) -> u32 {
        (**self).sector_size()
    }
    fn len(&self) -> u64 {
        (**self).len()
    }
    fn read_at(&mut self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        (**self).read_at(offset, buf)
    }
    fn write_at(&mut self, offset: u64, buf: &[u8]) -> io::Result<()> {
        (**self).write_at(offset, buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        (**self).flush()
    }
}

impl<D: BlockDevice + ?Sized> BlockDevice for Box<D> {
    fn sector_size(&self) -> u32 {
        (**self).sector_size()
    }
    fn len(&self) -> u64 {
        (**self).len()
    }
    fn read_at(&mut self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        (**self).read_at(offset, buf)
    }
    fn write_at(&mut self, offset: u64, buf: &[u8]) -> io::Result<()> {
        (**self).write_at(offset, buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        (**self).flush()
    }
}

/// Rejects I/O a raw device would reject, so tests on images catch it too.
pub(crate) fn check_io(sector_size: u32, len: u64, offset: u64, count: usize) -> io::Result<()> {
    let sector = u64::from(sector_size);
    let count = count as u64;
    if !offset.is_multiple_of(sector) || !count.is_multiple_of(sector) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("unaligned I/O: offset {offset}, length {count}, sector size {sector}"),
        ));
    }
    match offset.checked_add(count) {
        Some(end) if end <= len => Ok(()),
        _ => Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            format!(
                "I/O past the end of the device: offset {offset}, length {count}, device {len}"
            ),
        )),
    }
}

pub(crate) fn valid_sector_size(sector_size: u32) -> io::Result<()> {
    if sector_size.is_power_of_two() && (512..=65536).contains(&sector_size) {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("unsupported sector size {sector_size}"),
        ))
    }
}

#[cfg(unix)]
pub(crate) fn pread(file: &File, offset: u64, buf: &mut [u8]) -> io::Result<()> {
    std::os::unix::fs::FileExt::read_exact_at(file, buf, offset)
}

#[cfg(unix)]
pub(crate) fn pwrite(file: &File, offset: u64, buf: &[u8]) -> io::Result<()> {
    std::os::unix::fs::FileExt::write_all_at(file, buf, offset)
}

#[cfg(windows)]
pub(crate) fn pread(file: &File, mut offset: u64, mut buf: &mut [u8]) -> io::Result<()> {
    use std::os::windows::fs::FileExt;
    while !buf.is_empty() {
        match file.seek_read(buf, offset) {
            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(n) => {
                buf = &mut buf[n..];
                offset += n as u64;
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

#[cfg(windows)]
pub(crate) fn pwrite(file: &File, mut offset: u64, mut buf: &[u8]) -> io::Result<()> {
    use std::os::windows::fs::FileExt;
    while !buf.is_empty() {
        match file.seek_write(buf, offset) {
            Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
            Ok(n) => {
                buf = &buf[n..];
                offset += n as u64;
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

/// A disk image in a regular file. Enforces sector alignment like a raw device.
#[derive(Debug)]
pub struct ImageFile {
    file: File,
    sector_size: u32,
    len: u64,
}

impl ImageFile {
    /// Creates (or truncates) an image of `len` bytes. On APFS and most Unix
    /// filesystems the file is sparse until written.
    pub fn create(path: &Path, len: u64, sector_size: u32) -> io::Result<Self> {
        valid_sector_size(sector_size)?;
        if !len.is_multiple_of(u64::from(sector_size)) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "image length is not a multiple of the sector size",
            ));
        }
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)?;
        file.set_len(len)?;
        Ok(Self {
            file,
            sector_size,
            len,
        })
    }

    pub fn open(path: &Path, sector_size: u32) -> io::Result<Self> {
        valid_sector_size(sector_size)?;
        let file = OpenOptions::new().read(true).write(true).open(path)?;
        let len = file.metadata()?.len();
        if !len.is_multiple_of(u64::from(sector_size)) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "image length is not a multiple of the sector size",
            ));
        }
        Ok(Self {
            file,
            sector_size,
            len,
        })
    }
}

impl BlockDevice for ImageFile {
    fn sector_size(&self) -> u32 {
        self.sector_size
    }
    fn len(&self) -> u64 {
        self.len
    }
    fn read_at(&mut self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        check_io(self.sector_size, self.len, offset, buf.len())?;
        pread(&self.file, offset, buf)
    }
    fn write_at(&mut self, offset: u64, buf: &[u8]) -> io::Result<()> {
        check_io(self.sector_size, self.len, offset, buf.len())?;
        pwrite(&self.file, offset, buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.file.sync_data()
    }
}

/// An in-memory device that only stores sectors that are not all zero, so
/// tests can use devices of many gigabytes.
#[derive(Debug, Clone)]
pub struct MemoryDevice {
    sector_size: u32,
    len: u64,
    sectors: std::collections::HashMap<u64, Box<[u8]>>,
}

impl MemoryDevice {
    pub fn new(len: u64, sector_size: u32) -> io::Result<Self> {
        valid_sector_size(sector_size)?;
        if !len.is_multiple_of(u64::from(sector_size)) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "device length is not a multiple of the sector size",
            ));
        }
        Ok(Self {
            sector_size,
            len,
            sectors: std::collections::HashMap::new(),
        })
    }

    /// Bytes of memory held for non-zero sectors.
    pub fn stored_bytes(&self) -> u64 {
        self.sectors.len() as u64 * u64::from(self.sector_size)
    }
}

impl BlockDevice for MemoryDevice {
    fn sector_size(&self) -> u32 {
        self.sector_size
    }
    fn len(&self) -> u64 {
        self.len
    }
    fn read_at(&mut self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        check_io(self.sector_size, self.len, offset, buf.len())?;
        let size = self.sector_size as usize;
        let first = offset / u64::from(self.sector_size);
        for (i, chunk) in buf.chunks_mut(size).enumerate() {
            match self.sectors.get(&(first + i as u64)) {
                Some(data) => chunk.copy_from_slice(data),
                None => chunk.fill(0),
            }
        }
        Ok(())
    }
    fn write_at(&mut self, offset: u64, buf: &[u8]) -> io::Result<()> {
        check_io(self.sector_size, self.len, offset, buf.len())?;
        let size = self.sector_size as usize;
        let first = offset / u64::from(self.sector_size);
        for (i, chunk) in buf.chunks(size).enumerate() {
            let index = first + i as u64;
            if chunk.iter().all(|&b| b == 0) {
                self.sectors.remove(&index);
            } else {
                self.sectors.insert(index, chunk.into());
            }
        }
        Ok(())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_rejects_unaligned_io() {
        let dir = tempfile::tempdir().unwrap();
        let mut img = ImageFile::create(&dir.path().join("a.img"), 8192, 512).unwrap();
        let mut buf = [0u8; 512];
        assert!(img.read_at(1, &mut buf).is_err());
        assert!(img.read_at(0, &mut buf[..100]).is_err());
        assert!(img.read_at(8192, &mut buf).is_err());
        assert!(img.write_at(7680, &buf).is_ok());
        assert!(img.write_at(512 * 17, &buf).is_err());
    }

    #[test]
    fn memory_device_round_trips_and_stays_sparse() {
        let mut dev = MemoryDevice::new(1 << 40, 512).unwrap();
        let data = [7u8; 1024];
        dev.write_at(1 << 39, &data).unwrap();
        let mut back = [0u8; 1024];
        dev.read_at(1 << 39, &mut back).unwrap();
        assert_eq!(back, data);
        assert_eq!(dev.stored_bytes(), 1024);
        dev.write_at(1 << 39, &[0u8; 1024]).unwrap();
        assert_eq!(dev.stored_bytes(), 0);
    }

    #[test]
    fn odd_sector_sizes_are_rejected() {
        assert!(MemoryDevice::new(4096, 520).is_err());
        assert!(MemoryDevice::new(4096, 256).is_err());
        assert!(MemoryDevice::new(4097, 512).is_err());
    }
}
