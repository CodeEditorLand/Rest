//! # CLI::Run::Watch::Inject: the live-reload client in served HTML
//!
//! ## Contract
//!
//! - `Marker_Begin` / `Marker_End`: the comment pair that delimits the injected
//!   block.
//! - `Fn(Target:&Path, Port:u16) -> usize`: walks `Target` for `.html` files
//!   (skipping `Static`, `node_modules` and `_astro`), replaces an existing
//!   marked block or inserts one before `</body>` (appends when there is no
//!   body), and returns the number of files changed. Idempotent: a file whose
//!   block already names `Port` is left untouched.
//! - `Fn_File(File:&Path, Port:u16) -> bool`: the same patch for one HTML file
//!   (the workbench template the server route renders).
//! - Refuses nothing: an unreadable or unwritable file is skipped.
//!
//! ## Limits
//!
//! - Only `.html` files are patched; JS modules are not touched.
//! - The script is inline; the page's CSP must allow inline scripts (Land's CSP
//!   does).

use std::path::{Path, PathBuf};

/// Opening marker of the injected block.
pub const Marker_Begin:&str = "<!-- __LAND_LIVE_RELOAD_BEGIN__ -->";

/// Closing marker of the injected block.
pub const Marker_End:&str = "<!-- __LAND_LIVE_RELOAD_END__ -->";

/// The compiled `Inject/LiveReload.ts` program: the live-reload EventSource
/// client.
const Live_Reload_Program:&str =
	crate::Rewrite::Script!("CLI/Run/Watch/Inject/LiveReload");

/// The block text for `Port`.
fn Block(Port:u16) -> String {
	let Script = Live_Reload_Program
		.trim_end()
		.replace("__LAND_PORT__", &Port.to_string());

	format!("{Marker_Begin}<script>{Script}</script>{Marker_End}")
}

/// Patch one HTML text: replace the marked block or insert one before
/// `</body>` (append when there is no body).
pub fn Patch_Text(Text:&str, Port:u16) -> String {
	let Block = Block(Port);

	match (Text.find(Marker_Begin), Text.find(Marker_End)) {
		(Some(Begin), Some(End)) if End > Begin => {
			format!(
				"{}{}{}",
				&Text[..Begin],
				Block,
				&Text[End + Marker_End.len()..]
			)
		},

		_ => {
			match Text.rfind("</body>") {
				Some(At) => format!("{}{}{}", &Text[..At], Block, &Text[At..]),

				None => format!("{Text}{Block}"),
			}
		},
	}
}

/// Patch one HTML file; returns true when its bytes changed.
pub fn Fn_File(File:&Path, Port:u16) -> bool {
	let Ok(Text) = std::fs::read_to_string(File) else {
		return false;
	};

	let Next = Patch_Text(&Text, Port);

	if Next == Text {
		return false;
	}

	std::fs::write(File, Next).is_ok()
}

/// Patch every HTML file under `Target`; returns the number changed.
pub fn Fn(Target:&Path, Port:u16) -> usize {
	let mut Files:Vec<PathBuf> = Vec::new();

	Collect(Target, &mut Files);

	let mut Changed = 0;

	for File in Files {
		if Fn_File(&File, Port) {
			Changed += 1;
		}
	}

	Changed
}

/// Walk `Dir` for HTML files, skipping build-owned asset directories.
fn Collect(Dir:&Path, Out:&mut Vec<PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Each in Entries.flatten() {
		let Path = Each.path();

		if Path.is_dir() {
			let Name = Each.file_name();

			if matches!(
				Name.to_str(),
				Some(
					"Static"
						| "node_modules"
						| "_astro"
						| "Favicon"
						| "Isolation"
				)
			) {
				continue;
			}

			Collect(&Path, Out);

			continue;
		}

		if Path.extension().and_then(|Each| Each.to_str()) == Some("html") {
			Out.push(Path);
		}
	}
}
