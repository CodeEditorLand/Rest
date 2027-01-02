//! # Test::Build::Extension::Row: the typed extension test staging rows
//!
//! ## Contract
//!
//! - Declares the row leaves: `Module_Row` (one compiled, helper or generated output) and `File_Row` (one verbatim fixture or runner file).
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behaviour.

pub mod File_Row;

pub mod Module_Row;
