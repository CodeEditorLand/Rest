//! # Configuration::Stage::Transform::ImplDefault: the transformer option defaults
//!
//! ## Contract
//!
//! - `Default`: `Target` `esnext`, `ModuleFormat` `None`,
//!   `ExperimentalDecorators` true, and the remaining fields false.
//!
//! ## Limits
//!
//! - It is the standalone default.

impl Default for StageTransform {

	fn default() -> Self {
		Self {
			EmitDecoratorsMetadata:false,

			ExperimentalDecorators:true,

			JSX:false,

			Minify:false,

			ModuleFormat:crate::Configuration::ModuleFormat::ConfigurationModuleFormat::None,

			Target:"esnext".to_string(),

			UseDefineForClassFields:false,
		}
	}
}

use super::StageTransform;
