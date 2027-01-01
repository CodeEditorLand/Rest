//! # Test::Build::Config: the test compile policy derived from the product config
//!
//! ## Contract
//!
//! - `Policy_Version`: bumped when the test compile policy changes emitted
//!   bytes or provenance, so content-addressed compile caches and the artifact
//!   digest change with it.
//! - `Fn(&Compiler::Struct) -> Compiler::Struct`: the test compile policy:
//!   reuses the product compiler configuration (target, module spelling, module
//!   format, JSX, decorator flags, `useDefineForClassFields`) so test modules
//!   are emitted in the same dialect as the product tree, and forces the
//!   test-build output shape: `SourceMap: true` (stack traces map back to
//!   upstream TypeScript), `Minify: false`, `Mangle: false`, `Comments: true`,
//!   `Generated: false`. Type stripping is OXC's TypeScript transform driven by
//!   the product config; it is not re-implemented here.
//! - `Fingerprint(&Compiler::Struct) -> String`: SHA-256 over the canonical
//!   text of every option that affects emitted bytes, prefixed with
//!   `Policy_Version`; recorded as the artifact's `config.digest`, the
//!   certificate's `config/compiler` input row and the compile cache key.
//! - `Module_Format(&Compiler::Struct) -> &'static str`: the emitted module
//!   kind recorded per module (`esm`, `cjs`, `preserve`, `amd`, `umd`).
//! - `MUST NOT` mutate the caller's configuration: the product tree is compiled
//!   under the original config; only the test stage receives the derived copy.
//!
//! ## Limits
//!
//! - AMD/UMD are reported by `Module_Format` but are still refused by the
//!   product transformer (`Compiler::Stage::Transform`); this leaf does not add
//!   an emit path for them.
//! - The fingerprint covers the options Rest consumes; it does not hash the OXC
//!   crate version. A Rest rebuild changes the tree marker and the compile
//!   cache lives inside that tree, so a compiler upgrade cannot reuse old cache
//!   objects.

use crate::Configuration;

/// Version of the test compile policy; mixed into `Fingerprint`.
pub const Policy_Version: &str = "land-test-compile-policy/1";

/// Derive the test compile configuration from the product compiler config.
pub fn Fn(
	Config: &Configuration::Request::Compiler::RequestCompilerRow,
) -> Configuration::Request::Compiler::RequestCompilerRow {
	let mut Out = Config.clone();

	// Upstream tests are never minified or mangled: assertion messages, stack
	// frames and `#private` names stay readable, and source maps are always
	// emitted so a failure points at the original TypeScript line.
	Out.SourceMap = true;

	Out.Minify = false;

	Out.Mangle = false;

	Out.Comments = true;

	Out.Generated = false;

	Out
}

/// Content digest of every emitted-bytes option of a test compile config.
pub fn Fingerprint(
	Config: &Configuration::Request::Compiler::RequestCompilerRow,
) -> String {
	let Canonical = format!(
		"{Policy_Version}\n\
		 target={}\n\
		 module={}\n\
		 moduleFormat={}\n\
		 jsx={}\n\
		 emitDecoratorsMetadata={}\n\
		 experimentalDecorators={}\n\
		 useDefineForClassFields={}\n\
		 sourceMap={}\n\
		 minify={}\n\
		 mangle={}\n\
		 comments={}\n\
		 generated={}\n\
		 typeStrip=true\n",
		Config.Target,
		Config.Module,
		Config.ModuleFormat.As_str(),
		Config.JSX,
		Config.EmitDecoratorsMetadata,
		Config.ExperimentalDecorators,
		Config.UseDefineForClassFields,
		Config.SourceMap,
		Config.Minify,
		Config.Mangle,
		Config.Comments,
		Config.Generated,
	);

	Hosted::Digest::Bytes::Fn(Canonical.as_bytes())
}

/// The emitted module kind recorded per compiled module.
pub fn Module_Format(
	Config: &Configuration::Request::Compiler::RequestCompilerRow,
) -> &'static str {
	match Config.ModuleFormat {
		Configuration::ModuleFormat::ConfigurationModuleFormat::EsModule => {
			"esm"
		},

		Configuration::ModuleFormat::ConfigurationModuleFormat::CommonJS => {
			"cjs"
		},

		Configuration::ModuleFormat::ConfigurationModuleFormat::None => {
			"preserve"
		},

		Configuration::ModuleFormat::ConfigurationModuleFormat::Amd => "amd",

		Configuration::ModuleFormat::ConfigurationModuleFormat::Umd => "umd",
	}
}
