//! # Configuration::Stage::Transform::Fn: transformer options from the compiler
//!
//! ## Contract
//!
//! - `Fn(&Compiler::RequestCompilerRow) -> Self`: derives every transformer
//!   option from the compiler options; `JSX` comes from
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

impl StageTransform {
	/// Derive the transformer options from the compiler options.
	pub fn Fn(Config: &Compiler::RequestCompilerRow) -> Self {
		Self {
			EmitDecoratorsMetadata: Config.EmitDecoratorsMetadata,

			ExperimentalDecorators: Config.ExperimentalDecorators,

			JSX: Config.JSX(),

			Minify: Config.Minify,

			ModuleFormat: Config.ModuleFormat,

			Target: Config.Target.clone(),

			UseDefineForClassFields: Config.UseDefineForClassFields,
		}
	}
}

use crate::Configuration::Request::Compiler;
use super::StageTransform;
