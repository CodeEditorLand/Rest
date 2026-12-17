//! # Configuration::Compiler: the compiler's own options
//!
//! ## What this is
//!
//! The typed options a build is compiled under: target, module system,
//! decorator form, minification, the module format, source maps and comments.
//!
//! ## Why it exists
//!
//! Every stage derives its own options from this one value, so a build has
//! one answer to "what was asked for". The receipt a later pass publishes
//! is a rendering of this struct, not a second collection of flags.
//!
//! ## What it refuses
//!
//! - A patched default: a stage option is derived by `Parse::Fn`,
//!   `Transform::Fn` and `Generate::Fn`, never defaulted and then edited by the
//!   caller.
//! - A field no stage reads: `Strict` (a type-check option) and `TreeShaking`
//!   (a bundler concern) sat here and were read by nothing, so they were
//!   removed rather than left as flags that do nothing.
//! - A free-form module format: `ModuleFormat::Enum` is the only accepted
//!   spelling, and an unknown string parses to CommonJS explicitly.
//! - A format this crate cannot produce: AMD and UMD parse to their own
//!   variants and the transformer refuses them by name; `None` (preserve) is
//!   the default for a standalone invocation, and `From` derives the format
//!   from the module spelling the source declares.
//! - An unsupported target: the transformer refuses one it cannot resolve, so a
//!   target is either effective or an error.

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

	/// The module format the generator emits.
	pub ModuleFormat:ModuleFormat::Enum,

	/// Write a source map beside each emitted file and append the
	/// `//# sourceMappingURL=` comment that points at it.
	pub SourceMap:bool,

	/// Preserve comments in the generated output.
	pub Comments:bool,
}

impl Default for Struct {
	fn default() -> Self {
		Self {
			Target:"esnext".to_string(),

			Module:"commonjs".to_string(),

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

			// VS Code compatibility: the assignment form, which its pinned
			// tsconfig declares as `useDefineForClassFields: false`.
			UseDefineForClassFields:false,

			Minify:false,

			// Derived from `Module` by `From` and the CLI; the standalone
			// default preserves what each file already wrote.
			ModuleFormat:ModuleFormat::Enum::None,

			// VS Code's pinned `src/tsconfig.json` declares `sourceMap: false`.
			SourceMap:false,

			// Off keeps the bytes Rest emits today (comment-free modules);
			// upstream declares `removeComments: false`, which `From` inherits.
			Comments:false,
		}
	}
}

impl Struct {
	/// Whether JSX is enabled. JSX is detected from the file extension.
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
