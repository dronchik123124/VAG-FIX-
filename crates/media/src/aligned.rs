use std::io::{self, Read, Seek, SeekFrom, Write};

use crate::block::BlockDevice;

/// Byte-addressed access to a [`BlockDevice`].
///
/// Raw devices on Windows and macOS reject reads and writes that do not start
/// and end on a sector boundary, so partial sectors at either end are read,
/// patched and written back whole.
#[derive(Debug)]
pub struct Aligned<D> {
    device: D,
    scratch: Vec<u8>,
}

impl<D: BlockDevice> Aligned<D> {
    pub fn new(device: D) -> Self {
        let sector = device.sector_size() as usize;
        Self {
            device,
            scratch: vec![0; sector],
        }
    }

    pub fn len(&self) -> u64 {
        self.device.len()
    }

    pub fn is_empty(&self) -> bool {
        self.device.is_empty()
    }

    pub fn sector_size(&self) -> u32 {
        self.device.sector_size()
    }

    pub fn get_ref(&self) -> &D {
        &self.device
    }

    pub fn get_mut(&mut self) -> &mut D {
        &mut self.device
    }

    pub fn into_inner(self) -> D {
        self.device
    }

    fn check_range(&self, offset: u64, count: usize) -> io::Result<()> {
        match offset.checked_add(count as u64) {
            Some(end) if end <= self.device.len() => Ok(()),
            _ => Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                format!(
                    "I/O past the end of the device: offset {offset}, length {count}, device {}",
                    self.device.len()
                ),
            )),
        }
    }

    pub fn read_at(&mut self, offset: u64, buf: &mut [u8]) -> io::Result<()> {
        self.check_range(offset, buf.len())?;
        let sector = u64::from(self.device.sector_size());
        let mut pos = offset;
        let mut done = 0;
        while done < buf.len() {
            let in_sector = (pos % sector) as usize;
            let remaining = buf.len() - done;
            if in_sector == 0 && remaining as u64 >= sector {
                let whole = remaining - remaining % sector as usize;
                self.device.read_at(pos, &mut buf[done..done + whole])?;
                done += whole;
                pos += whole as u64;
            } else {
                let start = pos - in_sector as u64;
                self.device.read_at(start, &mut self.scratch)?;
                let take = remaining.min(self.scratch.len() - in_sector);
                buf[done..done + take].copy_from_slice(&self.scratch[in_sector..in_sector + take]);
                done += take;
                pos += take as u64;
            }
        }
        Ok(())
    }

    pub fn write_at(&mut self, offset: u64, buf: &[u8]) -> io::Result<()> {
        self.check_range(offset, buf.len())?;
        let sector = u64::from(self.device.sector_size());
        let mut pos = offset;
        let mut done = 0;
        while done < buf.len() {
            let in_sector = (pos % sector) as usize;
            let remaining = buf.len() - done;
            if in_sector == 0 && remaining as u64 >= sector {
                let whole = remaining - remaining % sector as usize;
                self.device.write_at(pos, &buf[done..done + whole])?;
                done += whole;
                pos += whole as u64;
            } else {
                let start = pos - in_sector as u64;
                let take = remaining.min(self.scratch.len() - in_sector);
                self.device.read_at(start, &mut self.scratch)?;
                self.scratch[in_sector..in_sector + take].copy_from_slice(&buf[done..done + take]);
                self.device.write_at(start, &self.scratch)?;
                done += take;
                pos += take as u64;
            }
        }
        Ok(())
    }

    pub fn flush(&mut self) -> io::Result<()> {
        self.device.flush()
    }
}

/// A byte range of a device (for example one partition) as a seekable stream,
/// which is what `fatfs` expects.
#[derive(Debug)]
pub struct DeviceRange<D> {
    inner: Aligned<D>,
    start: u64,
    len: u64,
    pos: u64,
}

impl<D: BlockDevice> DeviceRange<D> {
    pub fn new(inner: Aligned<D>, start: u64, len: u64) -> io::Result<Self> {
        match start.checked_add(len) {
            Some(end) if end <= inner.len() => Ok(Self {
                inner,
                start,
                len,
                pos: 0,
            }),
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!(
                    "range {start}+{len} does not fit a device of {} bytes",
                    inner.len()
                ),
            )),
        }
    }

    pub fn len(&self) -> u64 {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn start(&self) -> u64 {
        self.start
    }

    pub fn into_inner(self) -> Aligned<D> {
        self.inner
    }

    fn available(&self, wanted: usize) -> usize {
        let left = self.len.saturating_sub(self.pos);
        usize::try_from(left).map_or(wanted, |left| left.min(wanted))
    }
}

impl<D: BlockDevice> Read for DeviceRange<D> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.available(buf.len());
        if n == 0 {
            return Ok(0);
        }
        self.inner.read_at(self.start + self.pos, &mut buf[..n])?;
        self.pos += n as u64;
        Ok(n)
    }
}

impl<D: BlockDevice> Write for DeviceRange<D> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = self.available(buf.len());
        if n == 0 && !buf.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::WriteZero,
                "write past the end of the range",
            ));
        }
        self.inner.write_at(self.start + self.pos, &buf[..n])?;
        self.pos += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

impl<D: BlockDevice> Seek for DeviceRange<D> {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let target = match from {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::End(delta) => self.len.checked_add_signed(delta),
            SeekFrom::Current(delta) => self.pos.checked_add_signed(delta),
        };
        match target {
            Some(n) if n <= self.len => {
                self.pos = n;
                Ok(n)
            }
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "seek outside the range",
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::{ImageFile, MemoryDevice};
    use proptest::prelude::*;

    const DEVICE_LEN: u64 = 64 * 1024;

    fn ops() -> impl Strategy<Value = Vec<(u64, Vec<u8>)>> {
        prop::collection::vec(
            (0..DEVICE_LEN).prop_flat_map(|offset| {
                let max = (DEVICE_LEN - offset).min(5000) as usize;
                (Just(offset), prop::collection::vec(any::<u8>(), 0..=max))
            }),
            1..20,
        )
    }

    proptest! {
        #[test]
        fn unaligned_writes_match_a_plain_buffer(writes in ops(), sector in prop::sample::select(vec![512u32, 4096])) {
            let mut expected = vec![0u8; DEVICE_LEN as usize];
            let mut dev = Aligned::new(MemoryDevice::new(DEVICE_LEN, sector).unwrap());
            for (offset, data) in &writes {
                let start = *offset as usize;
                expected[start..start + data.len()].copy_from_slice(data);
                dev.write_at(*offset, data).unwrap();
            }
            let mut actual = vec![0u8; DEVICE_LEN as usize];
            dev.read_at(0, &mut actual).unwrap();
            prop_assert_eq!(&actual, &expected);
            for (offset, data) in &writes {
                let mut back = vec![0u8; data.len()];
                dev.read_at(*offset, &mut back).unwrap();
                let start = *offset as usize;
                prop_assert_eq!(&back[..], &expected[start..start + data.len()]);
            }
        }

        #[test]
        fn range_stream_matches_a_plain_buffer(writes in ops()) {
            let start = 4096u64;
            let len = DEVICE_LEN - 8192;
            let mut expected = vec![0u8; len as usize];
            let mut range = DeviceRange::new(Aligned::new(MemoryDevice::new(DEVICE_LEN, 512).unwrap()), start, len).unwrap();
            for (offset, data) in &writes {
                if *offset >= len {
                    continue;
                }
                let n = data.len().min((len - offset) as usize);
                expected[*offset as usize..*offset as usize + n].copy_from_slice(&data[..n]);
                range.seek(SeekFrom::Start(*offset)).unwrap();
                range.write_all(&data[..n]).unwrap();
            }
            range.seek(SeekFrom::Start(0)).unwrap();
            let mut actual = Vec::new();
            range.read_to_end(&mut actual).unwrap();
            prop_assert_eq!(actual, expected);
        }
    }

    #[test]
    fn range_never_touches_bytes_outside_it() {
        let mut range = DeviceRange::new(
            Aligned::new(MemoryDevice::new(DEVICE_LEN, 512).unwrap()),
            1000,
            3000,
        )
        .unwrap();
        range.write_all(&[0xAB; 3000]).unwrap();
        assert!(range.write(&[1]).is_err());
        assert!(range.seek(SeekFrom::Start(3001)).is_err());
        let mut dev = range.into_inner();
        let mut all = vec![0u8; DEVICE_LEN as usize];
        dev.read_at(0, &mut all).unwrap();
        assert!(all[..1000].iter().all(|&b| b == 0));
        assert!(all[1000..4000].iter().all(|&b| b == 0xAB));
        assert!(all[4000..].iter().all(|&b| b == 0));
    }

    #[test]
    fn aligned_works_on_an_image_file() {
        let dir = tempfile::tempdir().unwrap();
        let image = ImageFile::create(&dir.path().join("a.img"), DEVICE_LEN, 512).unwrap();
        let mut dev = Aligned::new(image);
        dev.write_at(511, b"hello").unwrap();
        let mut back = [0u8; 5];
        dev.read_at(511, &mut back).unwrap();
        assert_eq!(&back, b"hello");
        assert!(dev.write_at(DEVICE_LEN - 2, b"abc").is_err());
    }
}
