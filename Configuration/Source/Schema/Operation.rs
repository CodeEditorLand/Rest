//! # Schema::Operation: Operation category router
//!
//! ## Contract
//!
//! - Declares the `Operation` categories `Signatures` (API params, function
//!   forms and model functions), `Generation` (VSCode declarations, feature
//!   and ext-host parsing, diagnostics and source checks); each category
//!   router declares its children from `Operation/<Child>.rs`.
//! - Public re-export contract: `pub use Signatures::*;`, `pub use
//!   Generation::*;` preserve every old path `Operation::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Operation/Signatures.rs"]
pub mod Signatures;

#[path = "Operation/Generation.rs"]
pub mod Generation;

pub use Signatures::*;

pub use Generation::*;
