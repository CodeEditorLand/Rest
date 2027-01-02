//! # Compiler::Lifecycle::Run::Rebase::Normalised: normalise a path to forward-slash segments
//!
//! ## Contract
//!
//! - `Fn(Path:&str) -> String`: replaces every backslash with a forward slash.

/// Normalise a path to forward-slash segments.
pub(super) fn Fn(Path: &str) -> String { Spatial::Path::Slash::Fn(Path) }
