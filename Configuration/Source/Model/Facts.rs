//! # Model::Facts: read one fact table from the store or the generated tree
//!
//! ## Contract
//!
//! - `Read<T>(Name, Store, From_Store)`: when `Store` (`Knowledge.redb`)
//!   exists, reads the rows through `From_Store` (the store reader); when the
//!   store file is absent, reads `Generated/Facts/<Name>.json` (written by
//!   `Server::Fact` via `FactTable::Tree`, R17) into `Vec<T>`.
//! - `MUST` return an empty row set when the generated file is missing.
//!
//! ## Limits
//!
//! - The generated tree is read relative to the process working directory
//!   (`Element/Rest`), matching where `Server::Fact` writes it.
//! - A malformed generated file is an error naming the table; it is never
//!   silently read as empty.

/// Whether the legacy store path is explicitly enabled (`LAND_STORE_LEGACY=1`).
/// R17: by default the build reads and writes the generated trees only; the
/// store stays read-only/legacy unless this is set.
pub fn Legacy() -> bool {
	std::env::var("LAND_STORE_LEGACY").is_ok_and(|Value| Value == "1")
}

/// Read a fact table from the store when the legacy store path is enabled and
/// the store exists, else from the generated tree
/// (`Generated/Facts/<Name>.json`).
///
/// # Errors
///
/// Returns the store reader's error, or a message naming the table when the
/// generated file cannot be parsed.
pub fn Read<T>(
	Name:&str,

	Store:&std::path::Path,

	From_Store:fn(&std::path::Path) -> Result<Vec<T>, String>,
) -> Result<Vec<T>, String>
where
	T: serde::de::DeserializeOwned, {
	if Legacy() && Store.is_file() {
		return From_Store(Store);
	}

	let Path =
		std::path::Path::new("Generated/Facts").join(format!("{Name}.json"));

	match std::fs::read_to_string(&Path) {
		Ok(Text) => {
			serde_json::from_str(&Text)
				.map_err(|Cause| format!("fact tree {Name}: {Cause}"))
		},

		Err(_) => Ok(Vec::new()),
	}
}
