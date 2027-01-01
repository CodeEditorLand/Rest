//! # CLI::Run::Build::Watch: the `Watch` verb
//!
//! ## Contract
//!
//! - `BuildWatch`: the parsed arguments of one `Watch` run - the single-root
//!   mode (`Input`, `Output`, `Target`, `Module`, `SourceMaps`,
//!   `UseDefineForClassFields`, `JSX`, `Minify`, `Mangle`, `StripComments`,
//!   `Generated`) and the live workspace mode (`Live`, `Port`, `Variant`).
//! - `Fn(&Struct) -> anyhow::Result<()>`: with `--Input` and `--Output` (and no
//!   `--Live`) builds `Configuration::Request::Compile::Struct` with
//!   `Run::Options::Fn` and runs `Compiler::Lifecycle::Watch::Fn` over that
//!   root; with `--Live` (or neither root given) runs `Live::Fn` over the whole
//!   Land workspace.
//! - Refuses a half-specified single-root watch (`--Input` without `--Output`
//!   or the reverse) with an error naming the missing flag.
//! - `MUST` select the live mode only when `--Live` is set or both roots are
//!   absent (mechanism: the `match` on `(Input, Output, Live)`).
//!
//! ## Limits
//!
//! - Single-root mode rebuilds the changed file under `Output` with `Exclude`
//!   empty; the live workspace watch is described in `Live.rs`.

pub mod Fn;

pub mod Inject;

pub mod Live;

pub mod Model;

pub mod Mount;

pub mod Pipeline;

pub mod Reload;

pub mod Root;

/// The arguments of one `Watch` run.
pub struct BuildWatch {
	/// Directory to watch for TypeScript files (single-root mode).
	pub Input: Option<String>,

	/// Output directory for compiled JavaScript files (single-root mode).
	pub Output: Option<String>,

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

	/// Watch the whole workspace and reload the page.
	pub Live: bool,

	/// Live-reload port (`LiveReloadPort` env when unset).
	pub Port: Option<u16>,

	/// Sky shell variant the live loop builds (`Mountain` for the Tauri app).
	pub Variant: Option<String>,
}
