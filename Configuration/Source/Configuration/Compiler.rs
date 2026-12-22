//! # Configuration::Compiler: the compiler's own options
//!
//! ## Contract
//!
//! - `Struct`: the typed options a build is compiled under: `Target`, `Module`,
//!   `EmitDecoratorsMetadata`, `ExperimentalDecorators`,
//!   `UseDefineForClassFields`, `Minify`, `ModuleFormat`, `SourceMap` and
//!   `Comments`, plus `Generated` for a tracked generated tree whose emitted
//!   modules must be formatted and provenance-stamped.
//! - `Struct::From(&Declared) -> Self`: builds the options from the pinned
//!   upstream declarations, keeping the `Default` value for each setting the
//!   declaration does not state.
//! - `Struct::JSX(&self) -> bool`: always `false`.
//! - `MUST` derive `ModuleFormat` from the `Module` spelling, never leave it at
//!   a default that disagrees with it (mechanism: `ModuleFormat::Parse`).
//! - Refuses a free-form module format: `ModuleFormat::Enum` is the only
//!   accepted type, and an unknown string parses to CommonJS (mechanism:
//!   `match`).
//!
//! ## Limits
//!
//! - `JSX` is always `false`; JSX detection is not implemented here.
//! - AMD and UMD parse to their own variants and are refused later by the
//!   transformer, not here.

use crate::Configuration::ModuleFormat;

/// The compiler's typed options.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Struct {

	/// Target ECMAScript version (for example `esnext`).
	pub Target:String,

	/// Module system (`commonjs`, `esmodule`).
	pub Module:String,

	/// Emit decorator metadata.
	pub EmitDecoratorsMetadata:bool,

	/// Compile legacy (pre-TC39) decorators, as `experimentalDecorators` does.
	pub ExperimentalDecorators:bool,

	/// Use `defineForClassFields` (VS Code: false).
	pub UseDefineForClassFields:bool,

	/// Minify the generated output.
	pub Minify:bool,

	/// Rename `#private` class members to short names.
	pub Mangle:bool,

	/// The module format the generator emits.
	pub ModuleFormat:ModuleFormat::Enum,

	/// Write a source map beside each emitted file and append the
	/// `//# sourceMappingURL=` comment that points at it.
	pub SourceMap:bool,

	/// Preserve comments in the generated output.
	pub Comments:bool,

	/// Treat the emitted modules as generated: format them with the canonical
	/// TypeScript rules and stamp the provenance banner so `dum Format` skips
	/// them.
	#[serde(default)]
	pub Generated:bool,
}

impl Default for Struct {

	fn default() -> Self {
		Self {
			// Off keeps the bytes Rest emits today (comment-free modules);
			// upstream declares `removeComments: false`, which `From` inherits.
			Comments:false,

			// TypeScript's default, and VS Code's: its pinned
			// `tsconfig.base.json` sets `experimentalDecorators` but never
			// `emitDecoratorMetadata`. Emitting metadata adds a helper import
			// per decorated file - 3,173 of 12,389 in this tree - for a value
			// nothing reads.
			EmitDecoratorsMetadata:false,

			// VS Code's pinned `tsconfig.base.json` enables it; without it a
			// parameter decorator such as `@ILogService` reaches the output
			// verbatim and the emitted file is not JavaScript.
			ExperimentalDecorators:true,

			Minify:false,

			Mangle:false,

			Module:"commonjs".to_string(),

			// Derived from `Module` by `From` and the CLI; the standalone
			// default preserves what each file already wrote.
			ModuleFormat:ModuleFormat::Enum::None,

			// VS Code's pinned `src/tsconfig.json` declares `sourceMap: false`.
			SourceMap:false,

			Target:"esnext".to_string(),

			// Compiled output is ordinary JavaScript unless the caller names
			// it a generated tree (the Configuration modules are tracked).
			Generated:false,

			// VS Code compatibility: the assignment form, which its pinned
			// tsconfig declares as `useDefineForClassFields: false`.
			UseDefineForClassFields:false,
		}
	}
}

impl Struct {

	/// Whether JSX is enabled. Always `false`: these options never enable JSX.
	pub fn JSX(&self) -> bool { false }
}

impl Struct {

	/// Build the compiler options from the pinned upstream declarations.
	///
	/// The standalone `Default` stays: a `Rest` invocation outside a Land
	/// construction has no upstream to inherit from. A construction does, and
	/// this is how it says so - the value comes from the source, not from this
	/// module's opinion.
	pub fn From(Declared:&crate::Configuration::Effective::Declared) -> Self {
		let mut Each = Self::default();

		match &Declared.Target {
			Some(Target) => {
				Each.Target = Target.to_lowercase();
			},

			None => {},
		}

		match &Declared.Module {
			Some(Module) => {
				Each.Module = Module.to_lowercase();
			},

			None => {},
		}

		// The format is derived from the module spelling, never left at a
		// default that disagrees with it.
		Each.ModuleFormat = ModuleFormat::Enum::Parse(&Each.Module);

		match &Declared.ExperimentalDecorators {
			Some(Enabled) => {
				Each.ExperimentalDecorators = *Enabled;
			},

			None => {},
		}

		match &Declared.UseDefineForClassFields {
			Some(Enabled) => {
				Each.UseDefineForClassFields = *Enabled;
			},

			None => {},
		}

		match &Declared.SourceMap {
			Some(Enabled) => {
				Each.SourceMap = *Enabled;
			},

			None => {},
		}

		// `removeComments: false` means comments are kept.
		match &Declared.RemoveComments {
			Some(Removed) => {
				Each.Comments = !Removed;
			},

			None => {},
		}

		Each
	}
}
