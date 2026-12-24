//! # Rewrite::Shapes::Payload::Entry: Entry category router
//!
//! ## Contract
//!
//! - Declares the `Entry` categories `Entries` (workbench entries, webview,
//!   mac titlebar, part z and polling), `Optimizations` (lazy paint,
//!   interactivity, paint prime and telemetry off); each category router
//!   declares its children from `Entry/<Child>.rs`.
//! - Public re-export contract: `pub use Entries::*;`, `pub use
//!   Optimizations::*;` preserve every old path `Entry::<Child>`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub mod Entries;

pub mod Optimizations;

pub use Entries::*;

pub use Optimizations::*;
