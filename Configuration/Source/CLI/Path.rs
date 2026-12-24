//! # CLI::Path: the default walk path
//!
//! ## Contract
//!
//! - `Entry`: the walked entries.
//! - `Options`: the walk options.
//! - `Parallel`: the walk built concurrently.
//! - `Sequential`: the walk built sequentially.
//! - `Summary`: the walk summary.
//! - `Walk`: the walk itself.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Entry;

pub mod Options;

pub mod Parallel;

pub mod Sequential;

pub mod Summary;

pub mod Walk;
