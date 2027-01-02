//! # Configuration::Request::Compiler: the compiler's own options
//!
//! ## Contract
//!
//! - `RequestCompilerRow`: the typed options a build is compiled under:
//!   `Target`, `Module`, `EmitDecoratorsMetadata`, `ExperimentalDecorators`,
//!   `UseDefineForClassFields`, `JSX`, `Minify`, `ModuleFormat`, `SourceMap`
//!   and `Comments`, plus `Generated` for a tracked generated tree whose
//!   emitted modules must be formatted, provenance-stamped and carry the
//!   retitled JSDoc module header of their source module.
//! - `Struct::From(&Declared) -> Self`: builds the options from the pinned
//!   upstream declarations, keeping the `Default` value for each setting the
//!   declaration does not state.
//! - `Struct::JSX(&self) -> bool`: whether JSX is enabled for every file: the
//!   inherited `compilerOptions.jsx` option or the explicit `--JSX` flag.
//! - `MUST` derive `ModuleFormat` from the `Module` spelling, never leave it at
//!   a default that disagrees with it (mechanism: `ModuleFormat::Parse`).
//! - Refuses a free-form module format:
//!   `ModuleFormat::ConfigurationModuleFormat` is the only accepted type, and
//!   an unknown string parses to CommonJS (mechanism: `match`).
//!
//! ## Limits
//!
//! - `JSX` is the compiler-wide gate only; a `.tsx` or `.jsx` path is always
//!   parsed as JSX through `Classify::SourceType` regardless of this flag.
//! - AMD and UMD parse to their own variants and are refused later by the
//!   transformer, not here.

pub mod From;

pub mod ImplDefault;

pub mod JSX;

/// The compiler's typed options.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RequestCompilerRow {
	/// Target ECMAScript version (for example `esnext`).
	pub Target: String,

	/// Module system (`commonjs`, `esmodule`).
	pub Module: String,

	/// Emit decorator metadata.
	pub EmitDecoratorsMetadata: bool,

	/// Compile legacy (pre-TC39) decorators, as `experimentalDecorators` does.
	pub ExperimentalDecorators: bool,

	/// Use `defineForClassFields` (VS Code: false).
	pub UseDefineForClassFields: bool,

	/// Accept JSX syntax in any file, not only `.tsx`/`.jsx` paths. Inherited
	/// from `compilerOptions.jsx` and overridable by `--JSX`.
	#[serde(default)]
	pub JSX: bool,

	/// Minify the generated output.
	pub Minify: bool,

	/// Rename `#private` class members to short names.
	pub Mangle: bool,

	/// The module format the generator emits.
	pub ModuleFormat: ModuleFormat::ConfigurationModuleFormat,

	/// Write a source map beside each emitted file and append the
	/// `//# sourceMappingURL=` comment that points at it.
	pub SourceMap: bool,

	/// Preserve comments in the generated output.
	pub Comments: bool,

	/// Treat the emitted modules as generated: format them with the canonical
	/// TypeScript rules, stamp the provenance banner and write the retitled
	/// source module JSDoc header below the banner so `dum Format` skips them.
	#[serde(default)]
	pub Generated: bool,
}

use crate::Configuration::ModuleFormat;
