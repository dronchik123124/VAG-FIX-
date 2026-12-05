//! Block devices, partitioning and the FAT32 writer. Tests run against image
//! files and in-memory devices only, never real drives.

mod aligned;
mod block;
mod error;
mod fat;
mod manifest;
mod mbr;
mod verify;
mod writer;

pub use aligned::{Aligned, DeviceRange};
pub use block::{BlockDevice, ImageFile, MemoryDevice};
pub use error::{LabelError, MediaError, NameError};
pub use fat::{
    DEFAULT_CLUSTER_SIZE, FormatOptions, Volume, VolumeLabel, format_fat32, min_fat32_size,
    open_volume,
};
pub use manifest::{EntryKind, Manifest, ManifestEntry};
pub use mbr::{
    ALIGNMENT, PARTITION_TYPE_FAT32_LBA, Partition, plan_partition, read_partition,
    write_partition_table,
};
pub use verify::{Mismatch, MismatchKind, Unexpected, VerifyReport, verify_volume};
pub use writer::{MAX_FILE_SIZE, TreePlan, check_name, plan_tree, write_tree};
