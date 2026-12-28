//! # Fact::Manifest: the content-addressed snapshot committed with the fact tree
//!
//! ## Contract
//!
//! - `Commit_From(<Staging>, <LandRoot>, <Scanned>, <Skipped>) ->
//!   Result<Hosted::FactSnapshot::Manifest, String>`: reads every file the
//!   staged fact generation wrote (except the manifest itself), records its row
//!   count and SHA-256, records the upstream commit and every side-pass input
//!   digest, and returns the manifest. It writes nothing.
//! - `MUST` record every staged table; the fact pass now stages no JSON table
//!   (every scanned table, the reflected upstream side passes and the scan
//!   coverage are typed `Store::Upstream` rows), so `Tables` is normally empty.
//!   The store-backed tables are verified from their redb rows by
//!   `Maintain::Facts::Check` and the snapshot itself is published as the typed
//!   `Store::Upstream::FactSnapshot` row by `Fact::Stage::Commit`.
//! - Refuses a missing side-pass input as `Err` naming the path (a fact tree is
//!   not committed with incomplete provenance).
//! - `Land_Root()`: the Land root relative to Rest's working directory, derived
//!   from `Layout::Default` (never a hard-coded absolute path).
//!
//! ## Limits
//!
//! - Row counts are read from the staged JSON: an array counts its elements,
//!   any other document counts 0; the digest, not the count, is authoritative.
//! - Store-backed scanned fact tables (`services`, `consumers`, `channels`,
//!   `schemas`, `proxies`, `conditions`, `commands`, `keybindings`,
//!   `extensionpoints`, `menus`, `statefamilies`, `events`, `surfaces`,
//!   `mined`) are not staged files and are not recorded here.
//! - Directory inputs are recorded as one digest per file under the directory,
//!   sorted by relative path.
//! - It does not write or rename tables; `Fact::Stage` owns the transaction.

use std::path::{Path, PathBuf};

use Hosted::FactSnapshot::Manifest as Snapshot;

/// Generator name recorded in the manifest.
pub const Generator:&str = "Rest Fact";

/// Generator version recorded in the manifest.
pub const Version:&str = "1";

/// Upstream source root relative to the Land root.
pub const Upstream_Root:&str = "Dependency/Microsoft/Dependency/Editor";

/// Side-pass inputs outside the scanned source tree, relative to the Land root.
pub const Inputs:&[&str] = &[
	Common::Profile::Layout::Manifest::TauriConfiguration::Const,

	"Element/Sky/Source/Shell/RouteShell/Value/ShellTable.ts",

	"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/services/lifecycle/common/lifecycle.ts",

	"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",

	"Dependency/Microsoft/Dependency/Editor/src/vs/editor/common/services/languageFeatures.ts",

	"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.api.impl.ts",

	"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/api/common/extHost.protocol.ts",

	"Dependency/Microsoft/Dependency/Editor/src/vscode-dts/vscode.d.ts",

	"Require/Binaries.json",

	"Require/Packages.json",
];

/// Directory inputs whose every file is digested, relative to the Land root.
pub const Input_Directories:&[&str] = &[
	"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest",
];

/// The Land root relative to Rest's working directory.
pub fn Land_Root() -> PathBuf {

	let mut Root = PathBuf::from(crate::Layout::Default::Fn::Fn().Dependency);

	for _ in 0..4 {
		Root.pop();
	}

	if Root.as_os_str().is_empty() { PathBuf::from(".") } else { Root }
}

/// The current upstream commit, or an empty string when git cannot answer.
pub fn Upstream_Commit(Land_Root:&Path) -> String {

	let Upstream = Land_Root.join(Upstream_Root);

	match std::process::Command::new("git")
		.arg("-C")
		.arg(&Upstream)
		.args(["rev-parse", "HEAD"])
		.output()

	{
		Ok(Output) if Output.status.success() => {
			String::from_utf8_lossy(&Output.stdout).trim().to_string()
		},

		_ => String::new(),
	}
}

/// Count the rows in one staged table's JSON text.
fn Row_Count(Name:&str, Text:&str) -> usize {

	if Name == "meta.json" {
		return 0;
	}

	match serde_json::from_str::<serde_json::Value>(Text) {
		Ok(serde_json::Value::Array(Rows)) => Rows.len(),

		_ => 0,
	}
}

/// Every file under one directory, as `/`-separated paths relative to `Base`.
fn Walk_Directory(Base:&Path, Current:&Path, Out:&mut Vec<String>) {

	let Ok(Entries) = std::fs::read_dir(Current) else {
		return;
	};

	let mut Names:Vec<(String, PathBuf)> = Entries
		.filter_map(|Each| Each.ok())
		.map(|Each| {
			(Each.file_name().to_string_lossy().into_owned(), Each.path())
		})
		.collect();

	Names.sort_by(|Left, Right| Left.0.cmp(&Right.0));

	for (_, Path) in Names {
		if Path.is_dir() {
			Walk_Directory(Base, &Path, Out);
		} else if let Ok(Relative) = Path.strip_prefix(Base) {
			Out.push(
				Relative
					.components()
					.map(|Each| Each.as_os_str().to_string_lossy().into_owned())
					.collect::<Vec<_>>()
					.join("/"),
			);
		}
	}
}

/// Build the manifest for one fully staged fact generation.
///
/// # Errors
///
/// Returns a message naming the directory, table or missing side-pass input
/// that could not be read.
pub fn Commit_From(
	Staging:&Path,

	Land_Root:&Path,

	Scanned:usize,

	Skipped:usize,
) -> Result<Snapshot, String> {

	let mut Snapshot = Snapshot::New(Generator, Version);

	Snapshot.Upstream.Root = Upstream_Root.to_string();

	Snapshot.Upstream.Commit = Upstream_Commit(Land_Root);

	Snapshot.Upstream.Scanned = Scanned;

	Snapshot.Upstream.Skipped = Skipped;

	let Entries = std::fs::read_dir(Staging)
		.map_err(|Why| format!("fact staging {}: {Why}", Staging.display()))?;

	let mut Names:Vec<String> = Entries
		.filter_map(|Each| Each.ok())
		.map(|Each| Each.file_name().to_string_lossy().into_owned())
		.filter(|Name| Name.ends_with(".json"))
		.collect();

	Names.sort();

	for Name in &Names {
		let Path = Staging.join(Name);

		let Bytes = std::fs::read(&Path).map_err(|Why| {
			format!("fact staging read {}: {Why}", Path.display())
		})?;

		let Text = String::from_utf8_lossy(&Bytes);

		Snapshot.Add_Table(Name, Row_Count(Name, &Text), &Bytes);
	}

	for Relative in Inputs {
		let Path = Land_Root.join(Relative);

		let Bytes = std::fs::read(&Path)
			.map_err(|Why| format!("fact input {Relative}: {Why}"))?;

		Snapshot.Add_Input(*Relative, &Bytes);
	}

	for Relative in Input_Directories {
		let Directory = Land_Root.join(Relative);

		let mut Files:Vec<String> = Vec::new();

		Walk_Directory(&Directory, &Directory, &mut Files);

		Files.sort();

		for File in Files {
			let Path = Directory.join(&File);

			let Bytes = std::fs::read(&Path).map_err(|Why| {
				format!("fact input {Relative}/{File}: {Why}")
			})?;

			Snapshot.Add_Input(&format!("{Relative}/{File}"), &Bytes);
		}
	}

	Ok(Snapshot)
}
