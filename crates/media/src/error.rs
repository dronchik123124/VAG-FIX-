use std::io;
use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum MediaError {
    #[error("device of {size} bytes is too small (minimum {min} bytes)")]
    DeviceTooSmall { size: u64, min: u64 },
    #[error("device of {size} bytes is larger than an MBR partition table can address")]
    DeviceTooLarge { size: u64 },
    #[error("unsupported sector size {0} bytes")]
    SectorSize(u32),
    #[error("unsupported cluster size {0} bytes")]
    ClusterSize(u32),
    #[error("invalid volume label {label:?}: {reason}")]
    Label { label: String, reason: LabelError },
    #[error(
        "partition of {size} bytes is too small for FAT32 with {cluster_size}-byte clusters (minimum {min} bytes)"
    )]
    VolumeTooSmall {
        size: u64,
        cluster_size: u32,
        min: u64,
    },
    #[error(
        "partition of {size} bytes needs more clusters than FAT32 allows with {cluster_size}-byte clusters"
    )]
    VolumeTooLarge { size: u64, cluster_size: u32 },
    #[error("no FAT32 partition found")]
    NoPartition,
    #[error("the volume is not FAT32")]
    NotFat32,
    #[error("{path}: {size} bytes is over the FAT32 limit of 4 GiB minus one byte")]
    FileTooLarge { path: String, size: u64 },
    #[error("{path:?}: {reason}")]
    InvalidName { path: PathBuf, reason: NameError },
    #[error("{path} and {other} differ only in letter case, which FAT treats as the same name")]
    NameCollision { path: String, other: String },
    #[error("{path:?} is neither a regular file nor a directory")]
    UnsupportedFileType { path: PathBuf },
    #[error("{path} changed while it was being written")]
    SourceChanged { path: String },
    #[error(transparent)]
    Io(#[from] io::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum LabelError {
    #[error("empty")]
    Empty,
    #[error("longer than 11 characters")]
    TooLong,
    #[error("only uppercase ASCII letters, digits, spaces and _-!#$%&'()@^`{{}}~ are allowed")]
    InvalidCharacter,
    #[error("starts or ends with a space")]
    EdgeSpace,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum NameError {
    #[error("not valid Unicode")]
    NotUnicode,
    #[error("empty, \".\" or \"..\"")]
    Reserved,
    #[error("longer than 255 UTF-16 units")]
    TooLong,
    #[error("contains a character FAT does not allow")]
    InvalidCharacter,
    #[error("ends with a space or a dot, which Windows strips")]
    TrailingSpaceOrDot,
}

impl From<fatfs::Error<io::Error>> for MediaError {
    fn from(error: fatfs::Error<io::Error>) -> Self {
        MediaError::Io(error.into())
    }
}
