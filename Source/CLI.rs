//! # CLI: the command surface, the walk and the dispatch
//!
//! ## What this is
//!
//! One clap surface, one dispatcher, and the walk the default path runs:
//! the options a person passes, the entries the walk finds, and the two
//! orders those entries are built in.
//!
//! ## Why it exists
//!
//! A verb cannot exist in the parser and be missing from the dispatcher
//! when both live here. The long-flag spellings are the ones `run_tests.sh`
//! and the Output plugin already pass, so the surface stays compatible
//! while the identifiers behind it are PascalCase.
//!
//! ## What it refuses
//!
//! - A second dispatcher beside `Dispatch`.
//! - A re-export: a caller names the leaf (`CLI::Walk::Fn`).
//! - A derived flag spelling: every long flag is stated explicitly, because
//!   `--input`, `--output`, `--target` and `--module` are external names.
//!
//! Schema index: `CLI` declares the command surface and its dispatch.

pub mod Command;

pub mod Dispatch;

pub mod Entry;

pub mod Options;

pub mod Parallel;

pub mod Sequential;

pub mod Summary;

pub mod Walk;
