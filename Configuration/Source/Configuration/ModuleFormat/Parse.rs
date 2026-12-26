//! # Configuration::ModuleFormat::Parse: read a module format spelling
//!
//! ## Contract
//!
//! - `Parse(&str) -> Self`: reads a format from its spelling,
//!   case-insensitively; `esm`, `esnext`, `es`, `nodenext` and
//!   `node16`/`node18`/`node20` resolve to `EsModule`, and an unknown spelling
//!   resolves to `CommonJS`.
//! - Refuses a fallible parse: `Parse` returns a value, never an error
//!   (mechanism: `match` with a `_` arm).
//!
//! ## Limits
//!
//! - `Amd` and `Umd` are parsed here and refused later by the transformer.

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
}

use super::Enum;
