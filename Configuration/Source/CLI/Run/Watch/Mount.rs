//! # CLI::Run::Watch::Mount: the URL -> working-tree map the dev server serves
//!
//! ## Contract
//!
//! - `Entry { Url, Path }`: one mounted destination - `Url` is a
//!   `Store::Host::Entry` `To` (bundle-relative, e.g. `Static/Application/vs`),
//!   `Path` is the absolute source path (`Land/<From>`).
//! - `Table(Land) -> Vec<Entry>`: reads `Store::Host::Entry::Defaults()` for
//!   the `Tauri` host (`Mode == "Disk"`), mapping `To` to `Land/<From>`; rows
//!   whose source does not exist yet are kept (a request answers 404 until the
//!   producer writes it).
//! - `Resolve(Table, Request_Path) -> Option<PathBuf>`: strips the query and
//!   fragment, rejects `..` segments (on `/` and the host separator) and rooted
//!   or prefixed relative paths, normalizes the workbench spellings
//!   (`Static/Application/out/`, `Static/node_modules/`,
//!   `Static/node_modules.asar/`, `Static/extensions.manifest.json`), maps `/`
//!   and `/index.html` to the `index.html` row, and matches the longest mounted
//!   `Url` prefix (`/<Url>` exact, or `/<Url>/<rest>` under a directory);
//!   `None` when nothing owns the path or the request names a directory.
//! - Refuses a traversal path and an empty path as `None`.
//!
//! ## Limits
//!
//! - No directory index other than the explicit `/` -> `index.html` row.
//! - Does not verify that a resolved path stays inside the mounted directory
//!   beyond rejecting traversal and rooted or prefixed paths.

use std::path::{Path, PathBuf};

/// One mounted destination.
pub struct Entry {
	/// The bundle-relative URL prefix (`Static/Application/vs`).
	pub Url:String,

	/// The absolute source path on disk.
	pub Path:PathBuf,
}

/// The `Tauri` host's disk placements as URL -> source entries.
pub fn Table(Land:&Path) -> Vec<Entry> {
	let mut Out:Vec<Entry> = Vec::new();

	for Row in Store::Host::Entry::Defaults() {
		if Row.Host != "Tauri" || Row.Mode != "Disk" {
			continue;
		}

		Out.push(Entry { Url:Row.To.clone(), Path:Land.join(&Row.From) });
	}

	// The user extensions root (`$HOME/.fcd/extensions`) is served under
	// `/Local/extensions/` so an https dev page can load user-extension assets
	// (icons, themes) without a `vscode-file://` mixed-content block.
	if let Ok(Home) =
		std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE"))
	{
		let User = std::path::PathBuf::from(Home).join(".fcd/extensions");

		if User.is_dir() {
			Out.push(Entry { Url:String::from("Local/extensions"), Path:User });
		}
	}

	Out
}

/// Normalize a request path the way the workbench resolves its asset URLs:
/// strip `Static/Application/out/`, map `Static/node_modules/` and
/// `Static/node_modules.asar/` to `Static/Application/node_modules/` (VS Code's
/// `nodeModulesPath` is `vs/../../node_modules`, which the bundle serves from
/// the full `node_modules`), and map `Static/extensions.manifest.json` to the
/// root `extensions.manifest.json` (the builtin scanner fetches
/// `vs/../../extensions.manifest.json`).
fn Normalize(Relative:&str) -> String {
	let mut Text = match Relative.strip_prefix("Static/Application/out/") {
		Some(Rest) => format!("Static/Application/{Rest}"),

		None => Relative.to_string(),
	};

	for Prefix in ["Static/node_modules.asar/", "Static/node_modules/"] {
		if let Some(Rest) = Text.strip_prefix(Prefix) {
			Text = format!("Static/Application/node_modules/{Rest}");

			break;
		}
	}

	match Text.as_str() {
		"Static/extensions.manifest.json" => {
			String::from("extensions.manifest.json")
		},

		_ => Text,
	}
}

/// Map one request path (path + optional query) to the file it names.
pub fn Resolve(Mounts:&[Entry], Request_Path:&str) -> Option<PathBuf> {
	let Without_Query = match Request_Path.find(['?', '#']) {
		Some(At) => &Request_Path[..At],

		None => Request_Path,
	};

	if Without_Query.is_empty() {
		return None;
	}

	// Reject traversal before any join. On Windows `\` is a path separator
	// too, so a `..` segment hidden behind `\` must not reach `Path::join`.
	if Without_Query
		.split(|Each:char| Each == '/' || Each == std::path::MAIN_SEPARATOR)
		.any(|Each| Each == "..")
	{
		return None;
	}

	let Relative = Normalize(Without_Query.trim_start_matches('/'));

	let Relative = match Relative.is_empty() {
		true => String::from("index.html"),

		false => Relative,
	};

	let Relative = Relative.as_str();

	// Longest prefix wins so `Static/Application/vs` beats `Static`.
	let mut Best:Option<(&Entry, &str)> = None;

	for Entry in Mounts {
		let Url = Entry.Url.trim_end_matches('/');

		if Relative == Url {
			Best = match Best {
				Some((Current, _)) if Current.Url.len() >= Entry.Url.len() => {
					Best
				},

				_ => Some((Entry, "")),
			};

			continue;
		}

		if let Some(Rest) = Relative.strip_prefix(&format!("{Url}/")) {
			Best = match Best {
				Some((Current, _)) if Current.Url.len() >= Entry.Url.len() => {
					Best
				},

				_ => Some((Entry, Rest)),
			};
		}
	}

	let (Entry, Rest) = Best?;

	// A rooted path or a Windows drive prefix would make `Path::join`
	// discard the mount root; refuse it so a request cannot escape the
	// mounted tree.
	let Rooted =
		std::path::Path::new(Rest).components().next().is_some_and(|Each| {
			matches!(
				Each,
				std::path::Component::Prefix(_) | std::path::Component::RootDir
			)
		});

	if Rooted {
		return None;
	}

	let Resolved = match Rest.is_empty() {
		true => Entry.Path.clone(),

		false => Entry.Path.join(Rest),
	};

	match Resolved.is_file() {
		true => Some(Resolved),

		false => None,
	}
}
