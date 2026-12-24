//! # Reach::Query: what the compiled tree reaches and what it costs

/// The modules reachable from a set of entry paths.
pub mod Reachable;

/// The packages the compiled tree reaches from each side's entry.
pub mod Packages;

/// What one feature costs, by functionality rather than by file.
pub mod Cost;

/// Report how much of the tree the entries reach.
pub mod Fn;
