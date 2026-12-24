//! # Reach::Support: the specifier collector and path resolution

/// Collects import specifiers from anywhere in a module.
pub mod Collector;

/// Resolve a relative specifier against the importing file.
pub mod Resolve;

/// Collapse `..` and `.` without touching the filesystem.
pub mod Normalise;
