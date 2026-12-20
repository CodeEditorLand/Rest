//! # Configuration::Transform: the transformer options
//!
//! ## Contract
//!
//! - `Struct`: the OXC transformer options: `Target`, `ModuleFormat`,
//!   `EmitDecoratorsMetadata`, `ExperimentalDecorators`,
//!   `UseDefineForClassFields`, `JSX` and `Minify`.
//! - `Struct::default() -> Self`: `Target` is `esnext`, `ModuleFormat` is
//!   `None`, `ExperimentalDecorators` is `true`, and the remaining fields are
//!   `false`.
//! - `Struct::Fn(&Compiler::Struct) -> Self`: derives every transformer option
//!   from the compiler options; `JSX` comes from `Compiler::Struct::JSX()`.
//! - `MUST` keep the class-field form as the compiler's value: `Struct::Fn`
//!   copies `UseDefineForClassFields` verbatim (mechanism: field copy).
//!
//! ## Limits
//!
//! - `JSX` is copied from `Compiler::Struct::JSX()`, which always answers
//!   `false`; JSX detection is not implemented here.
//! - `Target` is a free string and is not validated here;
//!   `EnvironmentOptions::from_target` decides whether it resolves.
//!
//! Because: deriving the stage options beside the struct keeps one place that
//! knows the mapping from compiler options to transformer options.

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
			EmitDecoratorsMetadata:false,

			ExperimentalDecorators:true,

			JSX:false,

			Minify:false,

			ModuleFormat:crate::Configuration::ModuleFormat::Enum::None,

			Target:"esnext".to_string(),

			UseDefineForClassFields:false,
		}
	}
}

impl Struct {

	/// Derive the transformer options from the compiler options.
	pub fn Fn(Config:&Compiler::Struct) -> Self {
		Self {
			EmitDecoratorsMetadata:Config.EmitDecoratorsMetadata,

			ExperimentalDecorators:Config.ExperimentalDecorators,

			JSX:Config.JSX(),

			Minify:Config.Minify,

			ModuleFormat:Config.ModuleFormat,

			Target:Config.Target.clone(),

			UseDefineForClassFields:Config.UseDefineForClassFields,
		}
	}
}
