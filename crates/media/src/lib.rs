//! Block devices, partitioning and the FAT32 writer. Tests run against image
//! files and in-memory devices only, never real drives.

mod aligned;
mod block;

pub use aligned::{Aligned, DeviceRange};
pub use block::{BlockDevice, ImageFile, MemoryDevice};
