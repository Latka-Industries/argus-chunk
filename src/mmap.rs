//! Memory-mapped file open that keeps the [`File`] alive with the mapping.

use std::fs::File;
use std::io;
use std::path::Path;

use memmap2::Mmap;

/// Read-only memory map of a file.
///
/// Holds the [`File`] so the mapping remains valid for the lifetime of this
/// value.
pub struct MappedFile {
    _file: File,
    mmap: Mmap,
}

impl MappedFile {
    /// Open `path` read-only and map the whole file.
    ///
    /// # Errors
    ///
    /// Returns I/O errors from open or mmap.
    ///
    /// # Safety
    ///
    /// Relies on [`MmapOptions::map`](memmap2::MmapOptions::map); the caller
    /// must not truncate or rewrite the file while this mapping is live.
    pub fn open(path: impl AsRef<Path>) -> io::Result<Self> {
        let file = File::open(path.as_ref())?;
        // SAFETY: we retain `file` for the lifetime of `mmap`; external writers
        // mutating the path are undefined for sealed single-writer formats.
        let mmap = unsafe { memmap2::MmapOptions::new().map(&file)? };
        Ok(Self { _file: file, mmap })
    }

    /// Mapped bytes.
    #[inline]
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        &self.mmap
    }

    /// Byte length of the mapping.
    #[inline]
    #[must_use]
    pub fn len(&self) -> usize {
        self.mmap.len()
    }

    /// Whether the mapping is empty.
    #[inline]
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.mmap.is_empty()
    }
}

impl AsRef<[u8]> for MappedFile {
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn open_reads_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sample.bin");
        {
            let mut f = File::create(&path).unwrap();
            f.write_all(b"TESS").unwrap();
            f.write_all(&[0u8; 60]).unwrap();
        }
        let map = MappedFile::open(&path).unwrap();
        assert_eq!(map.len(), 64);
        assert_eq!(&map.as_bytes()[..4], b"TESS");
    }
}
