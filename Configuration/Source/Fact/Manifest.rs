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
//!   not committed with incomplete provenance). Side-pass inputs are digested
//!   through `Hosted::FactSnapshot::Manifest::Add_Input_File`, which streams
//!   each file without loading large inputs whole.
//! - `Land_Root()`: the Land root relative to Rest's working directory, derived
//!   from `Layout::Default` (never a hard-coded absolute path).
//!
//! ## Limits
//!
//! - Row counts are streamed from the staged JSON through a buffered reader:
//!   an array counts its elements without materializing rows, any other
//!   document, malformed text or trailing garbage counts 0; the digest, not the
//!   count, is authoritative. Staged table digests are streamed through
//!   `Hosted::FactSnapshot::Manifest::Add_Table_File`, so a staged table is
//!   never read whole into memory.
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

/// Count the rows in one staged table file without materializing any row: the
/// file is parsed from a buffered reader as a top-level array of `IgnoredAny`
/// elements, and any other document, malformed text or trailing garbage counts
/// 0 (the digest, not the count, is authoritative).
fn Row_Count(Name:&str, Path:&Path) -> usize {
	let Ok(File) = std::fs::File::open(Path) else {
		return 0;
	};

	Row_Count_Reader(Name, std::io::BufReader::new(File))
}

/// Count top-level array elements from any JSON reader.
fn Row_Count_Reader<Source:std::io::Read>(Name:&str, Source:Source) -> usize {
	if Name == "meta.json" {
		return 0;
	}

	struct Count(usize);

	impl<'de> serde::de::Visitor<'de> for Count {
		type Value = usize;

		fn expecting(
			&self,
			Formatter:&mut std::fmt::Formatter<'_>,
		) -> std::fmt::Result {
			Formatter.write_str("a JSON array")
		}

		fn visit_seq<Access>(
			mut self,
			mut Seq:Access,
		) -> Result<usize, Access::Error>
		where
			Access: serde::de::SeqAccess<'de>,
		{
			while Seq
				.next_element::<serde::de::IgnoredAny>()?
				.is_some()
			{
				self.0 += 1;
			}

			Ok(self.0)
		}
	}

	let mut Deserializer = serde_json::Deserializer::from_reader(Source);

	let Rows = serde::Deserializer::deserialize_seq(&mut Deserializer, Count(0));

	match (Rows, Deserializer.end()) {
		(Ok(Rows), Ok(())) => Rows,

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

		Snapshot
			.Add_Table_File(Name, Row_Count(Name, &Path), &Path)
			.map_err(|Why| {
				format!("fact staging read {}: {Why}", Path.display())
			})?;
	}

	for Relative in Inputs {
		let Path = Land_Root.join(Relative);

		Snapshot
			.Add_Input_File(*Relative, &Path)
			.map_err(|Why| format!("fact input {Relative}: {Why}"))?;
	}

	for Relative in Input_Directories {
		let Directory = Land_Root.join(Relative);

		let mut Files:Vec<String> = Vec::new();

		Walk_Directory(&Directory, &Directory, &mut Files);

		Files.sort();

		for File in Files {
			let Path = Directory.join(&File);

			let Relative_File = format!("{Relative}/{File}");

			Snapshot
				.Add_Input_File(&Relative_File, &Path)
				.map_err(|Why| format!("fact input {Relative_File}: {Why}"))?;
		}
	}

	Ok(Snapshot)
}

#[cfg(test)]
mod Test {
	use super::Row_Count_Reader;

	fn Count(Text:&str) -> usize {
		Row_Count_Reader("tables.json", std::io::Cursor::new(Text.as_bytes()))
	}

	#[test]
	fn Row_Count_Streams_Array_Elements_Without_Materializing_Rows() {
		assert_eq!(
			Row_Count_Reader("meta.json", std::io::Cursor::new(b"[1,2,3]".as_slice())),
			0
		);

		assert_eq!(Count("[{\"A\":1},{\"A\":2},{\"A\":3}]"), 3);

		assert_eq!(Count("[]"), 0);

		assert_eq!(Count("{\"A\":1}"), 0);

		assert_eq!(Count("[1,2"), 0);

		assert_eq!(Count("[1,2] trailing"), 0);

		assert_eq!(Count("[[1,2],[3]]"), 2);
	}
}
