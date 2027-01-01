//! # Configuration::Stage::Transform: the transformer options
//!
//! ## Contract
//!
//! - `StageTransform`: the OXC transformer options: `Target`, `ModuleFormat`,
//!   `EmitDecoratorsMetadata`, `ExperimentalDecorators`,
//!   `UseDefineForClassFields`, `JSX` and `Minify`.
//! - `Struct::default() -> Self`: `Target` is `esnext`, `ModuleFormat` is
//!   `None`, `ExperimentalDecorators` is `true`, and the remaining fields are
//!   `false`.
//! - `Struct::Fn(&Compiler::RequestCompilerRow) -> Self`: derives every
//!   transformer option from the compiler options; `JSX` comes from
//!   `Compiler::RequestCompilerRow::JSX()`.
//! - `MUST` keep the class-field form as the compiler's value: `Struct::Fn`
//!   copies `UseDefineForClassFields` verbatim (mechanism: field copy).
//!
//! ## Limits
//!
//! - `JSX` is copied from `Compiler::RequestCompilerRow::JSX()`, the
//!   compiler-wide gate; `.tsx`/`.jsx` paths are JSX through the source type
//!   even when it is off.
//! - `Target` is a free string and is not validated here;
//!   `EnvironmentOptions::from_target` decides whether it resolves.
//!
//! Because: deriving the stage options beside the struct keeps one place that
//! knows the mapping from compiler options to transformer options.

pub mod Fn;

pub mod ImplDefault;

/// The transformer options.
#[derive(Debug, Clone)]
pub struct StageTransform {
	/// Target ECMAScript version.
	pub Target: String,

	/// The module format the TypeScript transform emits.
	///
	/// Read by `Compiler::Stage::Transform`, which hands it to OXC's
	/// `EnvOptions::module`. That option is evaluated only by the TypeScript
	/// transform - `import =` / `export =` and namespaces - so a declaration
	/// here changes those forms and leaves plain `import`/`export` alone.
	pub ModuleFormat:
		crate::Configuration::ModuleFormat::ConfigurationModuleFormat,

	/// Emit decorator metadata.
	pub EmitDecoratorsMetadata: bool,

	/// Compile legacy (pre-TC39) decorators, as `experimentalDecorators` does.
	///
	/// VS Code's pinned `tsconfig.base.json` enables it, and without it a
	/// parameter decorator such as `@ILogService` is emitted verbatim into
	/// JavaScript - which is not valid JavaScript at all.
	pub ExperimentalDecorators: bool,

	/// Use `defineForClassFields` (VS Code: false).
	pub UseDefineForClassFields: bool,

	/// Accept JSX syntax.
	pub JSX: bool,

	/// Minify the generated output.
	pub Minify: bool,
}
