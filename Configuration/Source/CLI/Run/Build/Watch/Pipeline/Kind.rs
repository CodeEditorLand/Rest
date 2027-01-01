//! # CLI::Run::Build::Watch::Pipeline::Kind: the owner of one changed path
//!
//! ## Contract
//!
//! - `PipelineKindEnum`: the owner of a changed path - `VSCode(File)`, `Rewrite(File)`,
//!   `Rest(File)`, `Package(Name)` or `Rust`.
//!
//! ## Limits
//!
//! - A path nothing owns classifies as `None`, not as a kind.

/// The owner of one changed path.
pub enum PipelineKindEnum {

	/// A pinned Editor TypeScript module.
	VSCode(PathBuf),

	/// A Rest rewrite program, polyfill or stylesheet.
	Rewrite(PathBuf),

	/// A non-Rewrite Rest compiler source (Rust, TypeScript or manifest).
	Rest(PathBuf),

	/// A turbo workspace package.
	Package(String),

	/// The Mountain Rust tree.
	Rust,
}

use std::path::PathBuf;
