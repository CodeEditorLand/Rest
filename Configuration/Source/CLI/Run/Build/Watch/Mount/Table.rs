//! # CLI::Run::Build::Watch::Mount::Table: the Tauri host's disk placements
//!
//! ## Contract
//!
//! - `Fn(Land) -> Vec<Struct>`: reads
//!   `Store::Interface::Host::Declaration::Entry::Defaults()` for the `Tauri`
//!   host (`Mode == "Disk"`), mapping `To` to `Land/<From>`, and adds the user
//!   extensions root under `/Local/extensions/`.
//!
//! ## Limits
//!
//! - Rows whose source does not exist yet are kept.

/// The `Tauri` host's disk placements as URL -> source entries.
pub fn Fn(Land:&Path) -> Vec<Entry> {
	let mut Out:Vec<Entry> = Vec::new();

	for Row in Store::Interface::Host::Declaration::Entry::Defaults() {
		if Row.Host != "Tauri" || Row.Mode != "Disk" {
			continue;
		}

		Out.push(Entry { URL:Row.To.clone(), Path:Land.join(&Row.From) });
	}

	// The user extensions root (`$HOME/.fiddee/extensions`) is served under
	// `/Local/extensions/` so an https dev page can load user-extension assets
	// (icons, themes) without a `vscode-file://` mixed-content block.
	if let Ok(Home) =
		std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE"))
	{
		let User = std::path::PathBuf::from(Home).join(".fiddee/extensions");

		if User.is_dir() {
			Out.push(Entry { URL:String::from("Local/extensions"), Path:User });
		}
	}

	Out
}

use std::path::Path;

use super::Struct as Entry;
