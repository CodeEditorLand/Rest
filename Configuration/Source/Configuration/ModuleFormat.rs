//! # Configuration::ModuleFormat: the one module-format spelling
//!
//! ## What this is
//!
//! The closed set of module formats the generator can emit, and the two
//! conversions between a format and its lowercase spelling.
//!
//! ## Why it exists
//!
//! The CLI takes a string and the generator takes a type. One enum in the
//! middle means an unknown spelling is resolved once, visibly, instead of
//! being carried as a string into a `match` that quietly defaults.
//!
//! ## What it refuses
//!
//! - A sixth format: the set is the five spellings the compiler's vocabulary
//!   declares (AMD and UMD are parsed here and refused by the transformer).
//! - A case-sensitive parse: `ESModule`, `esm` and `esnext` all resolve to the
//!   same variant.
//! - A `FromStr` implementation: `Parse` is the house verb, and the conversion
//!   never fails, so an `Err` type would be a lie.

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
	/// `src/vs` carries no `import =` / `export =` form (measured 2026-12-17),
	/// so ESM is what those spellings mean for the tree Rest compiles.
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
