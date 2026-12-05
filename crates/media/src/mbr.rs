use mbrman::{CHS, MBRHeader, MBRPartitionEntry};

use crate::block::BlockDevice;
use crate::error::MediaError;

/// Partition start and size granularity, and the size of the areas wiped at
/// both ends of the device.
pub const ALIGNMENT: u64 = 1 << 20;

/// FAT32 with LBA addressing.
pub const PARTITION_TYPE_FAT32_LBA: u8 = 0x0C;

const MBR_SIZE: usize = 512;

/// The one partition of a prepared drive, in device sectors.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Partition {
    pub first_lba: u32,
    pub sectors: u32,
    pub sector_size: u32,
}

impl Partition {
    pub fn offset(&self) -> u64 {
        u64::from(self.first_lba) * u64::from(self.sector_size)
    }

    pub fn len(&self) -> u64 {
        u64::from(self.sectors) * u64::from(self.sector_size)
    }

    pub fn is_empty(&self) -> bool {
        self.sectors == 0
    }
}

/// The partition [`write_partition_table`] creates on a device of this size
/// and sector size.
pub fn plan_partition(len: u64, sector_size: u32) -> Result<Partition, MediaError> {
    crate::block::valid_sector_size(sector_size)
        .map_err(|_| MediaError::SectorSize(sector_size))?;
    let sector = u64::from(sector_size);
    let end = len / ALIGNMENT * ALIGNMENT;
    if end < 2 * ALIGNMENT {
        return Err(MediaError::DeviceTooSmall {
            size: len,
            min: 2 * ALIGNMENT,
        });
    }
    // MBR fields are 32-bit: start and start + size must both fit.
    if end / sector > u64::from(u32::MAX) {
        return Err(MediaError::DeviceTooLarge { size: len });
    }
    Ok(Partition {
        first_lba: (ALIGNMENT / sector) as u32,
        sectors: ((end - ALIGNMENT) / sector) as u32,
        sector_size,
    })
}

/// Wipes the first and last MiB of the device and writes an MBR with one
/// non-bootable FAT32 (LBA) partition from 1 MiB to the last whole MiB.
///
/// The wipe removes the primary and backup GPT headers and any old boot or
/// volume records, so nothing reading the drive later falls back to them.
pub fn write_partition_table<D: BlockDevice>(
    device: &mut D,
    disk_signature: [u8; 4],
) -> Result<Partition, MediaError> {
    let partition = plan_partition(device.len(), device.sector_size())?;
    let zeros = vec![0u8; ALIGNMENT as usize];
    device.write_at(0, &zeros)?;
    device.write_at(device.len() - ALIGNMENT, &zeros)?;

    let first = partition.first_lba;
    let last = first + (partition.sectors - 1);
    let mut header = MBRHeader::new(disk_signature);
    header.partition_1 = MBRPartitionEntry {
        boot: 0,
        first_chs: chs(first),
        sys: PARTITION_TYPE_FAT32_LBA,
        last_chs: chs(last),
        starting_lba: first,
        sectors: partition.sectors,
    };
    let bytes = header.to_bytes().map_err(mbr_error)?;
    let mut sector0 = vec![0u8; device.sector_size() as usize];
    sector0[..MBR_SIZE].copy_from_slice(&bytes);
    device.write_at(0, &sector0)?;
    device.flush()?;
    Ok(partition)
}

/// The first MBR partition if it is FAT32 and lies inside the device.
pub fn read_partition<D: BlockDevice>(device: &mut D) -> Result<Partition, MediaError> {
    let mut sector0 = vec![0u8; device.sector_size() as usize];
    device.read_at(0, &mut sector0)?;
    let mut bytes = [0u8; MBR_SIZE];
    bytes.copy_from_slice(&sector0[..MBR_SIZE]);
    let header = MBRHeader::from_bytes(&bytes).map_err(|_| MediaError::NoPartition)?;
    let entry = &header.partition_1;
    // 0x0B is FAT32 with CHS addressing, still common on cards formatted elsewhere.
    if !matches!(entry.sys, 0x0B | 0x0C) || entry.sectors == 0 {
        return Err(MediaError::NoPartition);
    }
    let partition = Partition {
        first_lba: entry.starting_lba,
        sectors: entry.sectors,
        sector_size: device.sector_size(),
    };
    if partition.first_lba == 0 || partition.offset() + partition.len() > device.len() {
        return Err(MediaError::NoPartition);
    }
    Ok(partition)
}

/// CHS for the 255-head, 63-sector geometry every OS assumes; addresses past
/// cylinder 1023 get the conventional 1023/254/63 marker.
fn chs(lba: u32) -> CHS {
    const HEADS: u32 = 255;
    const SECTORS: u32 = 63;
    let cylinder = lba / (HEADS * SECTORS);
    if cylinder > 1023 {
        return CHS::new(1023, 254, 63);
    }
    CHS::new(
        cylinder as u16,
        ((lba / SECTORS) % HEADS) as u8,
        (lba % SECTORS + 1) as u8,
    )
}

fn mbr_error(error: mbrman::Error) -> MediaError {
    MediaError::Io(std::io::Error::new(
        std::io::ErrorKind::InvalidData,
        error.to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::{ImageFile, MemoryDevice};

    const GIB: u64 = 1 << 30;
    const SIGNATURE: [u8; 4] = [0x56, 0x41, 0x47, 0x46];

    /// Leaves a protective MBR, GPT headers at LBA 1 and the last LBA and a
    /// stale FAT boot sector, the way a stick formatted on a Mac arrives.
    fn dirty<D: BlockDevice>(device: &mut D) {
        let sector = device.sector_size() as usize;
        let mut buf = vec![0xA5u8; sector];
        buf[..8].copy_from_slice(b"EFI PART");
        device.write_at(sector as u64, &buf).unwrap();
        let last = device.len() - sector as u64;
        device.write_at(last, &buf).unwrap();
        let mut stale = vec![0x5Au8; sector];
        stale[510] = 0x55;
        stale[511] = 0xAA;
        device.write_at(0, &stale).unwrap();
    }

    fn check<D: BlockDevice>(device: &mut D) {
        dirty(device);
        let written = write_partition_table(device, SIGNATURE).unwrap();
        let sector = u64::from(device.sector_size());

        let mut sector0 = vec![0u8; sector as usize];
        device.read_at(0, &mut sector0).unwrap();
        let mut bytes = [0u8; 512];
        bytes.copy_from_slice(&sector0[..512]);
        let header = MBRHeader::from_bytes(&bytes).unwrap();
        assert_eq!(header.disk_signature, SIGNATURE);
        assert_eq!(header.bootstrap_code, [0; 440]);
        let p = &header.partition_1;
        assert_eq!(p.sys, 0x0C);
        assert_eq!(p.boot, 0);
        assert_eq!(p.starting_lba, 2048);
        let end = u64::from(p.starting_lba + p.sectors) * sector;
        assert_eq!(end % ALIGNMENT, 0);
        assert!(device.len() - end < ALIGNMENT);
        for unused in [
            &header.partition_2,
            &header.partition_3,
            &header.partition_4,
        ] {
            assert!(unused.is_unused());
        }
        assert_eq!(read_partition(device).unwrap(), written);
        assert_eq!(written.offset(), ALIGNMENT);
        assert_eq!(written.offset() + written.len(), end);

        let mut buf = vec![0u8; sector as usize];
        device.read_at(sector, &mut buf).unwrap();
        assert!(buf.iter().all(|&b| b == 0), "GPT header left at LBA 1");
        device.read_at(device.len() - sector, &mut buf).unwrap();
        assert!(
            buf.iter().all(|&b| b == 0),
            "GPT header left at the last LBA"
        );
    }

    #[test]
    fn image_64_mib() {
        let dir = tempfile::tempdir().unwrap();
        let mut image = ImageFile::create(&dir.path().join("d.img"), 64 << 20, 512).unwrap();
        check(&mut image);
        let p = read_partition(&mut image).unwrap();
        assert_eq!(p.sectors, 63 * 2048);
    }

    // On NTFS a write at the end of a large file zero-fills everything before
    // it, so the multi-gigabyte image files only run where files are sparse.
    #[cfg(unix)]
    #[test]
    fn sparse_images_1_64_and_300_gib() {
        let dir = tempfile::tempdir().unwrap();
        for size in [GIB, 64 * GIB, 300 * GIB] {
            let path = dir.path().join("d.img");
            let mut image = ImageFile::create(&path, size, 512).unwrap();
            check(&mut image);
            drop(image);
            std::fs::remove_file(&path).unwrap();
        }
    }

    #[test]
    fn memory_devices_of_common_sizes() {
        for size in [GIB, 64 * GIB, 300 * GIB, 7_948_206_080, 15_931_539_456] {
            check(&mut MemoryDevice::new(size, 512).unwrap());
        }
    }

    #[test]
    fn size_not_a_whole_mib_is_rounded_down() {
        let size = 30_752_000 * 512; // a "16 GB" stick
        let mut device = MemoryDevice::new(size, 512).unwrap();
        let p = write_partition_table(&mut device, SIGNATURE).unwrap();
        assert_eq!(p.offset() + p.len(), size / ALIGNMENT * ALIGNMENT);
    }

    #[test]
    fn four_kib_sectors_start_at_one_mib() {
        let mut device = MemoryDevice::new(GIB, 4096).unwrap();
        let p = write_partition_table(&mut device, SIGNATURE).unwrap();
        assert_eq!(p.first_lba, 256);
        assert_eq!(p.offset(), ALIGNMENT);
        assert_eq!(read_partition(&mut device).unwrap(), p);
    }

    #[test]
    fn tiny_and_huge_devices_are_refused() {
        let mut tiny = MemoryDevice::new(2 * ALIGNMENT - 512, 512).unwrap();
        assert!(matches!(
            write_partition_table(&mut tiny, SIGNATURE),
            Err(MediaError::DeviceTooSmall { .. })
        ));
        assert_eq!(tiny.stored_bytes(), 0, "refused device was written to");
        let mut huge = MemoryDevice::new(3 << 40, 512).unwrap();
        assert!(matches!(
            write_partition_table(&mut huge, SIGNATURE),
            Err(MediaError::DeviceTooLarge { .. })
        ));
    }

    #[test]
    fn chs_follows_the_usual_geometry() {
        assert_eq!(chs(0), CHS::new(0, 0, 1));
        assert_eq!(chs(2048), CHS::new(0, 32, 33));
        assert_eq!(chs(u32::MAX), CHS::new(1023, 254, 63));
    }

    #[test]
    fn foreign_tables_are_not_read_as_ours() {
        let mut device = MemoryDevice::new(GIB, 512).unwrap();
        assert!(matches!(
            read_partition(&mut device),
            Err(MediaError::NoPartition)
        ));
        let mut header = MBRHeader::new(SIGNATURE);
        header.partition_1 = MBRPartitionEntry {
            boot: 0,
            first_chs: CHS::empty(),
            sys: 0xEE,
            last_chs: CHS::empty(),
            starting_lba: 1,
            sectors: 1000,
        };
        device.write_at(0, &header.to_bytes().unwrap()).unwrap();
        assert!(matches!(
            read_partition(&mut device),
            Err(MediaError::NoPartition)
        ));
    }
}
