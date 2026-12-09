//! # Configuration: the typed options every pass reads
//!
//! ## What this is
//!
//! The option shapes of the crate: the compiler's own options, the walk
//! options the `compile` verb builds, and the per-stage options the parser,
//! transformer, generator, bundler, NLS and worker passes read.
//!
//! ## Why it exists
//!
//! One shape per question, addressed by its own path. The pipeline derives
//! a stage's options from the compiler's options in one place
//! (`Parse::Fn`, `Transform::Fn`, `Generate::Fn`), so an option cannot be
//! defaulted in one pass and patched in another without the difference
//! being visible here.
//!
//! ## What it refuses
//!
//! - A second spelling of one option set.
//! - An untyped string where an enum belongs: `ModuleFormat` is the only
//!   spelling of a module format the compiler accepts.
//! - A default hidden in the consumer: every default lives in `Default` beside
//!   the struct that owns the field.
//!
//! Schema index: `Configuration` declares the option shapes of the crate.

pub mod Bundle;

pub mod Compile;

pub mod Compiler;

pub mod Effective;

pub mod Generate;

pub mod ModuleFormat;

pub mod NLS;

pub mod Parse;

pub mod PrivateField;

pub mod Transform;

pub mod Worker;
