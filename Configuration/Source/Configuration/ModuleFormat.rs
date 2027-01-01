//! # Configuration::ModuleFormat: the one module-format spelling
//!
//! ## Contract
//!
//! - `ConfigurationModuleFormat`: the closed set of module formats the
//!   generator can emit - `CommonJS` (default), `EsModule`, `Amd`, `Umd` and
//!   `None`.
//! - `Enum::Parse(&str) -> Self`: reads a format from its spelling,
//!   case-insensitively; `esm`, `esnext`, `es`, `nodenext` and
//!   `node16`/`node18`/`node20` resolve to `EsModule`, and an unknown spelling
//!   resolves to `CommonJS`.
//! - `Enum::As_str(&self) -> &'static str`: the lowercase spelling the format
//!   serialises as.
//! - Refuses a fallible parse: `Parse` returns a value, never an error
//!   (mechanism: `match` with a `_` arm).
//!
//! ## Limits
//!
//! - `Amd` and `Umd` are parsed here and refused later by the transformer.
//! - No `FromStr` implementation: an `Err` type would never be produced.

pub mod As_str;

pub mod Parse;

/// The module format the generator emits.
#[derive(
	Debug,
	Clone,
	Copy,
	PartialEq,
	Eq,
	serde::Serialize,
	serde::Deserialize,
	Default,
)]
#[serde(rename_all = "lowercase")]
pub enum ConfigurationModuleFormat {
	/// CommonJS (`require` / `module.exports`); the default.
	#[default]
	CommonJS,

	/// ECMAScript modules (`import` / `export`).
	EsModule,

	/// Asynchronous Module Definition.
	Amd,

	/// Universal Module Definition.
	Umd,

	/// Preserve the original imports and exports.
	None,
}
