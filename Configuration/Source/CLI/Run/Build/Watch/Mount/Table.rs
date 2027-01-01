//! # CLI::Run::Build::Watch::Mount::Table: the Tauri host's disk placements
//!
//! ## Contract
//!
//! - `Fn(Land) -> Vec<Struct>`: reads
//!   `Bundle::ResourceTable::Collect::From_Host("Tauri")` (`Mode::Disk` rows),
//!   mapping `Destination` to `Land/<Source>`, and adds the user extensions
//!   root under `/Local/extensions/`.
//!
//! ## Limits
//!
//! - Rows whose source does not exist yet are kept.

/// The `Tauri` host's disk placements as URL -> source entries.
pub fn Fn(Land: &Path) -> Vec<Entry> {
	let mut Out: Vec<Entry> = Vec::new();

	for Row in Common::Bundle::ResourceTable::Collect::From_Host("Tauri").Rows {
		if Row.Mode != Common::Bundle::ResourceTable::Model::Mode::Disk {
			continue;
		}

		Out.push(Entry {
			URL: Row.Destination.clone(),

			Path: Land.join(&Row.Source),
		});
	}

	// The user extensions root (`$HOME/.fiddee/extensions`) is served under
	// `/Local/extensions/` so an https dev page can load user-extension assets
	// (icons, themes) without a `vscode-file://` mixed-content block.
	if let Some(Home) = Hosted::Environment::Read::String("HOME")
		.or_else(|| Hosted::Environment::Read::String("USERPROFILE"))
	{
		let User = std::path::PathBuf::from(Home).join(".fiddee/extensions");

		if User.is_dir() {
			Out.push(Entry {
				URL: String::from("Local/extensions"),
				Path: User,
			});
		}
	}

	Out
}

use std::path::Path;

use super::WatchMount as Entry;
