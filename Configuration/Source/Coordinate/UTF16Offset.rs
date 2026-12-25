//! # Coordinate::UTF16Offset: a UTF-16 code-unit position in one source text

/// A UTF-16 code-unit position in one source text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct Struct(pub u32);
