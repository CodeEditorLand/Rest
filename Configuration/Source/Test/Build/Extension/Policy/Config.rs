//! # Test::Build::Extension::Policy::Config: the extension test compile policy derived from the product config
//!
//! ## Contract
//!
//! - `Fn(&Configuration::Request::Compiler::RequestCompilerRow)`: derives `Test::Build::Config::Fn` and forces `module: commonjs` and CommonJS module format.
//!
//! ## Limits
//!
//! - Derived from the product config; no I/O.

/// Derive the extension test compile policy from the product config.
pub fn Fn(
	Config: &Configuration::Request::Compiler::RequestCompilerRow,
) -> Configuration::Request::Compiler::RequestCompilerRow {
	let mut Out = crate::Test::Build::Config::Fn(Config);

	// Upstream extension tsconfigs compile with `module: commonjs`; the
	// TypeScript transform must see CommonJS so `export =` is lowered.
	Out.Module = "commonjs".to_string();

	Out.ModuleFormat =
		Configuration::ModuleFormat::ConfigurationModuleFormat::CommonJS;

	Out
}

use crate::Configuration;
