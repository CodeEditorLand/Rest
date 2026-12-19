//! # Configuration::ModuleFormat: the one module-format spelling
//!
//! ## Contract
//!
//! - `Enum`: the closed set of module formats the generator can emit -
//!   `CommonJS` (default), `EsModule`, `Amd`, `Umd` and `None`.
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
pub enum Enum {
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

impl Enum {
	/// Read a module format from its lowercase spelling.
	///
	/// `nodenext` and `node16`/`node18`/`node20` resolve to `EsModule`: the
	/// pinned editor's `package.json` declares `"type": "module"` and its
	/// `src/vs` carries no `import =` / `export =` form, so ESM is what those
	/// spellings mean for the tree Rest compiles.
	pub fn Parse(Value:&str) -> Self {
		match Value.to_lowercase().as_str() {
			"esmodule" | "esm" | "esnext" | "es" | "nodenext" | "node16"
			| "node18" | "node20" => Enum::EsModule,

			"amd" => Enum::Amd,

			"umd" => Enum::Umd,

			"none" => Enum::None,

			_ => Enum::CommonJS,
		}
	}

	/// The lowercase spelling this format serialises as.
	pub fn As_str(&self) -> &'static str {
		match self {
			Enum::CommonJS => "commonjs",

			Enum::EsModule => "esmodule",

			Enum::Amd => "amd",

			Enum::Umd => "umd",

			Enum::None => "none",
		}
	}
}
