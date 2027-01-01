//! # CLI::Run::Build::Compile: the `Compile` verb
//!
//! ## Contract
//!
//! - `BuildCompileRow`: the parsed arguments of one `Compile` run: `Input`,
//!   `Output`, `Target`, `Module`, `SourceMaps`, `UseDefineForClassFields`,
//!   `JSX`, `Parallel`, `Minify`, `Mangle`, `StripComments`, `Generated`,
//!   `Exclude`, `Define` and `DefineFile`.
//! - `Fn(&Struct) -> anyhow::Result<()>`: builds
//!   `Configuration::Request::Compile::Struct` from the arguments - `Input`,
//!   `Output`, `Parallel`, `Exclude`, and `Run::Options::Fn` - runs
//!   `Compiler::Lifecycle::Run::Fn`, then applies the store's fold rules to the
//!   output through `Apply::Defines::Fn` and prints the folded and refused
//!   counts. The implicit `__DEV__`, `__TRACK_DISPOSABLES__` and
//!   `__INCREMENT__` globals come from `Common::Build::Dev` and
//!   `Common::Build::Increment` unless the caller explicitly supplied them.
//! - Refuses a missing `--Input` or `--Output` at parse time (mechanism:
//!   required clap arguments) and a compiler error (mechanism:
//!   `anyhow::Result`); fold refusals are printed, not returned.
//!
//! ## Limits
//!
//! - The separator and suffix of `Entry` are not flags; the default carries
//!   both.
//! - Fold refusals do not change the returned `Ok`.

pub mod Defines;

pub mod Fn;

/// The arguments of one `Compile` run.
pub struct BuildCompileRow {
	/// Input directory containing TypeScript files.
	pub Input: String,

	/// Output directory for compiled JavaScript files.
	pub Output: String,

	/// ECMAScript target.
	pub Target: String,

	/// Module system.
	pub Module: String,

	/// Whether to emit source maps.
	pub SourceMaps: bool,

	/// Whether to use `defineForClassFields`.
	pub UseDefineForClassFields: bool,

	/// Accept JSX syntax in any file, not only `.tsx`/`.jsx`.
	pub JSX: bool,

	/// Whether to minify the generated JavaScript.
	pub Minify: bool,

	/// Whether to rename `#private` class members to short names.
	pub Mangle: bool,

	/// Whether to drop comments from the generated JavaScript.
	pub StripComments: bool,

	/// Whether the emitted modules are generated output: format and stamp
	/// them.
	pub Generated: bool,

	/// Whether to compile in parallel.
	pub Parallel: bool,

	/// Path fragments the compile skips.
	pub Exclude: Vec<String>,

	/// Compile-time global defines (`KEY=VALUE`): each becomes a `Global`
	/// fold rule applied to the emitted JavaScript.
	pub Define: Vec<String>,

	/// File of `KEY=VALUE` defines, one per line.
	pub DefineFile: Option<String>,
}
