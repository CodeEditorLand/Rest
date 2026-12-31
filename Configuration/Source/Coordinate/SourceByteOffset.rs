//! # Coordinate::SourceByteOffset: a UTF-8 byte position in one source text

/// A UTF-8 byte position in one source text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct CoordinateSourceByteOffset(pub u32);
