//! **argus-chunk** — Argus watches over chunk IO.
//!
//! Little-endian wire primitives, bounds-checked spans, and raw/zstd codecs
//! shared by Tetration and Tessera. Domain layouts (superblocks, index rows,
//! catalogs) stay in those crates.
//!
//! ```rust
//! use argus::le::{LeReader, LeWriter, align8};
//!
//! assert_eq!(align8(9), 16);
//!
//! let mut buf = [0u8; 16];
//! {
//!     let mut w = LeWriter::new(&mut buf);
//!     w.put_bytes(b"TESS");
//!     w.put_u32(0);
//!     w.put_u64(64);
//! }
//! let mut r = LeReader::new(&buf);
//! assert_eq!(&r.take_4(), b"TESS");
//! assert_eq!(r.take_u32(), 0);
//! assert_eq!(r.take_u64(), 64);
//! ```

pub mod codec;
pub mod le;
pub mod mmap;

pub use codec::{CodecError, PayloadCodec, decode, encode};
pub use le::{
    BufferTooShort, LeReader, LeWriter, SpanError, align8, checked_subslice, checked_u64_byte_span,
    padding_to_align8,
};
pub use mmap::MappedFile;
