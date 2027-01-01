//! # CLI::Run::Build::Bundle: bundle one entry with Rolldown
//!
//! ## Contract
//!
//! - `BuildBundle`: the bundle request - entry, output file, format, platform,
//!   target, minify, source maps, externals, defines and define file, aliases,
//!   banner and keep-names.
//! - `Fn(&Struct) -> anyhow::Result<()>`: maps the request to
//!   `Bundler::Options::PathOptionsRow` and runs Rolldown; refuses an unknown
//!   format or platform, a malformed define, or a Rolldown failure (mechanism:
//!   `anyhow::Result`).
//!
//! ## Limits
//!
//! - One entry per invocation; `Bundle::Rolldown` owns multi-entry bundles.
//! - A define value is passed through as written (shell quotes JSON strings).

pub mod Fn;

/// One `Rest Bundle` request.
pub struct BuildBundle {
	/// Entry module to bundle.
	pub Entry: String,

	/// Output file.
	pub Out: String,

	/// Output format (`esm`, `cjs`, `iife`, `umd`).
	pub Format: String,

	/// Target platform (`node`, `browser`, `neutral`).
	pub Platform: String,

	/// Target environment for the transform (for example `esnext`, `es2015`).
	pub Target: String,

	/// Minify the output.
	pub Minify: bool,

	/// Emit a source map.
	pub SourceMaps: bool,

	/// Modules never bundled.
	pub External: Vec<String>,

	/// `KEY=VALUE` compile-time defines.
	pub Define: Vec<String>,

	/// File of `KEY=VALUE` defines, one per line.
	pub DefineFile: Option<String>,

	/// `specifier=replacement` aliases.
	pub Alias: Vec<String>,

	/// Banner text prepended to the bundle.
	pub Banner: Option<String>,

	/// Keep function names when minifying.
	pub KeepNames: bool,
}
