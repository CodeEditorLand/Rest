//! # Boundary::Scan: boundary text and manifest scanners

/// Line-numbered hits of a forbidden token in code lines.
pub mod Scan_Text;

/// Forbidden dependency names declared in a Cargo manifest.
pub mod Deps_Of;

/// `pub use` facade lines found in product source, line-numbered.
pub mod Facades_Of;
