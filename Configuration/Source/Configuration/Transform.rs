//! # Configuration::Transform: the transformer options
//!
//! ## What this is
//!
//! What the OXC transformer is told: the target, the module format, whether
//! decorator metadata is emitted, the decorator form, the class-field form,
//! JSX and minification.
//!
//! ## Why it exists
//!
//! The transformer reads the target and the class-field form, and both are
//! also compiler options. Deriving them here means the one place that
//! knows the mapping is beside the struct, and `Compile` only overrides the
//! class-field form when the caller asked for the other one.
//!
//! ## What it refuses
//!
//! - A second default: every field is copied from the compiler options.
//! - An unknown target: `EnvironmentOptions::from_target` decides whether the
//!   target resolves, and the transformer reports one it cannot.
//! - A hidden override: the class-field form is overridden in
//!   `Compiler::Struct::Compile`, visibly, per call.

use crate::Configuration::Compiler;

/// The transformer options.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Target ECMAScript version.
	pub Target:String,

	/// The module format the TypeScript transform emits.
	///
	/// Read by `Compiler::Transform`, which hands it to OXC's
	/// `EnvOptions::module`. That option is evaluated only by the TypeScript
	/// transform - `import =` / `export =` and namespaces - so a declaration
	/// here changes those forms and leaves plain `import`/`export` alone.
	pub ModuleFormat:crate::Configuration::ModuleFormat::Enum,

	/// Emit decorator metadata.
	pub EmitDecoratorsMetadata:bool,

	/// Compile legacy (pre-TC39) decorators, as `experimentalDecorators` does.
	///
	/// VS Code's pinned `tsconfig.base.json` enables it, and without it a
	/// parameter decorator such as `@ILogService` is emitted verbatim into
	/// JavaScript - which is not valid JavaScript at all.
	pub ExperimentalDecorators:bool,

	/// Use `defineForClassFields` (VS Code: false).
	pub UseDefineForClassFields:bool,

	/// Accept JSX syntax.
	pub JSX:bool,

	/// Minify the generated output.
	pub Minify:bool,
}

impl Default for Struct {
	fn default() -> Self {
		Self {
			Target:"esnext".to_string(),

			ModuleFormat:crate::Configuration::ModuleFormat::Enum::None,

			// Matches the compiler default: TypeScript emits no decorator
			// metadata unless asked, and VS Code does not ask.
			EmitDecoratorsMetadata:false,

			ExperimentalDecorators:true,

			UseDefineForClassFields:false,

			JSX:false,

			Minify:false,
		}
	}
}

impl Struct {
	/// Derive the transformer options from the compiler options.
	pub fn Fn(Config:&Compiler::Struct) -> Self {
		Self {
			Target:Config.Target.clone(),

			ModuleFormat:Config.ModuleFormat,

			EmitDecoratorsMetadata:Config.EmitDecoratorsMetadata,

			// Carried from the compiler options: VS Code's pinned tsconfig
			// enables `experimentalDecorators`; without it a parameter
			// decorator reaches the output verbatim.
			ExperimentalDecorators:Config.ExperimentalDecorators,

			// Carried from the compiler options: VS Code compatibility is the
			// assignment form (`useDefineForClassFields: false`).
			UseDefineForClassFields:Config.UseDefineForClassFields,

			JSX:Config.JSX(),

			Minify:Config.Minify,
		}
	}
}
