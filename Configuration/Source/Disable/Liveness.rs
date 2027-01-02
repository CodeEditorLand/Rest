//! # Disable::Liveness: build-time DCE driven by the derived contribution liveness table
//!
//! ## Contract
//!
//! - `Enabled() -> bool`: opt-in gate read from `LAND_CONTRIBUTION_DCE` (`1`,
//!   `true` or `on`, case-insensitive). Unset or any other value keeps the
//!   legacy path unchanged: no selections and no log lines.
//! - `Fn(Out, Existing) -> Vec<Selection::DisableSelectionRow>`: when enabled,
//!   evaluates the generated `ContributionLiveness` table
//!   (`Configuration/Generated/ContributionLiveness.rs`, emitted by `Maintain
//!   ContributionGraph Emit`) and returns one
//!   `Selection::DisableSelectionRow` per module that survives every guard.
//! - `Guard(Out, Rows, Existing) -> Vec<Verdict>`: deterministic compiled-tree
//!   check, sorted by compiled module. A row is kept (never blanked) when the
//!   graph disposition is not `Candidate`, the compiled file is missing
//!   (`not-compiled`), `Disable::Retained::Fn` withholds it
//!   (`retained-service`), `Existing` already selects it (`already-selected`),
//!   any other compiled `.js` imports it (`imported-by:<importer>`), or any
//!   other compiled `.js` mentions its stem or basename
//!   (`referenced-by:<importer>`). Only a row with none of those is `rust`.
//! - `Fn` prints one `dce\t<disposition>\t<module>\t<reason>` line per table
//!   row plus a `dce\tsummary\t...` line when enabled, and nothing when
//!   disabled.
//! - `MUST` be called by `Server::Product::Fn` only through `Fn`, so the
//!   witness and store `Disable` rows stay the default selection source.
//! - The table is a bounded compile-time Rust projection owned by
//!   `Maintain.ContributionGraph` (regen `cargo run -q -p Maintain --
//!   ContributionGraph Emit`) and compiled into Rest through `#[path]`; it is
//!   not a `Store::Derived` row set or runtime redb lookup because the guard
//!   runs per compiled tree at build time and the plan is bound to the
//!   profile/graph digests. Do not hand-edit the generated table.
//!
//! ## Limits
//!
//! - The contribution graph only walks `workbench.common/desktop/web.main.ts`.
//!   A `High` candidate can still be reachable from the sessions window, the
//!   extension host, the standalone editor or the browser/electron boot
//!   entries. The compiled-tree importer guard is the authority that keeps such
//!   modules: the opt-in pass blanks only a candidate with no compiled importer
//!   and no textual reference in the compiled tree, never one whose graph walk
//!   missed a shipped entry.
//! - The guard walks compiled `.js` with OXC through the shared
//!   `Syntactic::TypeScript::Rewrite::Import_Specifier::Fn` for relative static
//!   `import`/`export ... from`, literal dynamic `import("...")` and literal
//!   `require("...")`, and keeps substring mentions of the module stem or
//!   basename for rows no compiled import reaches. A module loaded only through
//!   a computed specifier with no textual trace would not be seen.
//! - `Disable::Fn` replaces the module body with `Disable::Body`; this pass
//!   never deletes files.
//! - The guard scans the whole compiled tree once per build only when enabled;
//!   the scan cost scales with the compiled `.js` file count of that tree.

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::{Retained, Selection, Subject};

#[path = "../../Generated/ContributionLiveness.rs"]
pub mod Table;

/// The environment variable that opts a build into liveness-driven DCE.
pub const Environment: &str = "LAND_CONTRIBUTION_DCE";

/// Whether the opt-in liveness-driven DCE pass is enabled for this build.
pub fn Enabled() -> bool {
	match Hosted::Environment::Read::String(Environment) {
		Some(Value) => {
			matches!(
				Value.trim().to_ascii_lowercase().as_str(),
				"1" | "true" | "on"
			)
		},

		None => false,
	}
}

/// One table row handed to the compiled-tree guard.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Candidate {
	/// Compiled `.js` locator, relative to the compiled tree root.
	pub Compiled: String,

	/// Graph disposition (`Candidate` or `Kept`).
	pub Disposition: String,

	/// Graph reason.
	pub Reason: String,
}

/// What the guard decided for one table row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Verdict {
	/// Compiled `.js` locator.
	pub Module: String,

	/// `rust` (blank the module) or `kept`.
	pub Disposition: String,

	/// Stable kebab-case reason, naming the first importer when kept.
	pub Reason: String,
}

/// Resolve a relative specifier from `From` against the candidate locators.
fn Resolve(
	From: &str,

	Spec: &str,

	Known: &BBTreeSet<String>,
) -> Option<String> {
	if !Spec.starts_with('.') {
		return None;
	}

	let Parent = From.rsplit_once('/').map(|(Dir, _)| Dir).unwrap_or("");

	let mut Segments: Vec<&str> =
		Parent.split('/').filter(|Each| !Each.is_empty()).collect();

	for Part in Spec.split('/') {
		match Part {
			"." | "" => {},

			".." => {
				Segments.pop();
			},

			Other => Segments.push(Other),
		}
	}

	let Base = Segments.join("/");

	let Base = match Base.strip_suffix(".js") {
		Some(Stripped) => Stripped.to_string(),

		None => Base,
	};

	for Each in [format!("{Base}.js"), Base] {
		if Known.contains(&Each) {
			return Some(Each);
		}
	}

	None
}

/// Every compiled `.js` file under `Out`, sorted by slash-normalised relative
/// path.
fn Compiled_Files(Out: &Path) -> Vec<(String, PathBuf)> {
	let mut Files: Vec<(String, PathBuf)> = Vec::new();

	for Entry in walkdir::WalkDir::new(Out) {
		let Ok(Entry) = Entry else {
			continue;
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		let Path = Entry.path();

		if Path.extension().and_then(|Each| Each.to_str()) != Some("js") {
			continue;
		}

		let Ok(Relative) = Path.strip_prefix(Out) else {
			continue;
		};

		let Relative = Spatial::Path::Slash::Fn(&Relative.to_string_lossy());

		Files.push((Relative, Path.to_path_buf()));
	}

	Files.sort_by(|A, B| A.0.cmp(&B.0));

	Files
}

/// Evaluate the table rows against the compiled tree `Out`.
///
/// Pure with respect to `Rows` and `Existing`; reads `Out` only. The result is
/// sorted by compiled module and never depends on filesystem enumeration
/// order.
pub fn Guard(
	Out: &Path,

	Rows: &[Candidate],

	Existing: &[Selection::DisableSelectionRow],
) -> Vec<Verdict> {
	let mut Selected: BBTreeMap<String, &Candidate> = BBTreeMap::new();

	for Row in Rows {
		if Row.Compiled.is_empty() {
			continue;
		}

		Selected.entry(Row.Compiled.clone()).or_insert(Row);
	}

	if Selected.is_empty() {
		return Vec::new();
	}

	let Known: BBTreeSet<String> = Selected.keys().cloned().collect();

	let Files = Compiled_Files(Out);

	let mut Importers: BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	for (Relative, Path) in &Files {
		let Ok(Text) = Hosted::Scan::File::Text(Path) else {
			continue;
		};

		for Spec in
			Syntactic::TypeScript::Rewrite::Import_Specifier::Fn(&Text, Path)
		{
			let Some(Target) = Resolve(Relative, &Spec, &Known) else {
				continue;
			};

			if &Target != Relative {
				Importers.entry(Target).or_default().insert(Relative.clone());
			}
		}
	}

	// Textual mentions are only needed for rows no compiled import reaches.
	let Unimported: Vec<(String, String, String)> = Selected
		.iter()
		.filter(|(Compiled, _)| !Importers.contains_key(*Compiled))
		.map(|(Compiled, _)| {
			let Stem = Compiled
				.strip_suffix(".js")
				.unwrap_or(Compiled.as_str())
				.to_string();

			let Base =
				Stem.rsplit('/').next().unwrap_or(Stem.as_str()).to_string();

			(Compiled.as_str().to_string(), Stem, Base)
		})
		.collect();

	let mut Mentions: BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	if !Unimported.is_empty() {
		for (Relative, Path) in &Files {
			let Ok(File) = std::fs::File::open(Path) else {
				continue;
			};

			let mut Reader = std::io::BufReader::new(File);

			let mut Found: Vec<String> = Vec::new();

			let mut Line = String::new();

			let mut Failed = false;

			loop {
				Line.clear();

				match std::io::BufRead::read_line(&mut Reader, &mut Line) {
					Ok(0) => break,

					Ok(_) => {},

					Err(_) => {
						Failed = true;

						break;
					},
				}

				for (Compiled, Stem, Base) in &Unimported {
					if Compiled == Relative
						|| Found.iter().any(|Each| Each == Compiled)
					{
						continue;
					}

					if Line.contains(Stem.as_str())
						|| (Base.len() >= 8 && Line.contains(Base.as_str()))
					{
						Found.push(Compiled.clone());
					}
				}
			}

			if Failed {
				continue;
			}

			for Compiled in Found {
				Mentions.entry(Compiled).or_default().insert(Relative.clone());
			}
		}
	}

	let mut Verdicts: Vec<Verdict> = Vec::new();

	for (Compiled, Row) in &Selected {
		if Row.Disposition != "Candidate" {
			Verdicts.push(Verdict {
				Module: Compiled.clone(),
				Disposition: String::from("kept"),
				Reason: Row.Reason.clone(),
			});

			continue;
		}

		if !Out.join(Compiled).is_file() {
			Verdicts.push(Verdict {
				Module: Compiled.clone(),
				Disposition: String::from("kept"),
				Reason: String::from("not-compiled"),
			});

			continue;
		}

		if Retained::Fn(&Selection::DisableSelectionRow {
			Subject: Subject::DisableSubjectEnum::Contribution(format!(
				"ContributionLiveness:{Compiled}"
			)),

			Module: Compiled.clone(),
		}) {
			Verdicts.push(Verdict {
				Module: Compiled.clone(),
				Disposition: String::from("kept"),
				Reason: String::from("retained-service"),
			});

			continue;
		}

		if !matches!(
			crate::Disable::Fn::Fn(Existing, Compiled, ""),
			crate::Disable::Outcome::DisableOutcomeEnum::NotOwned
		) {
			Verdicts.push(Verdict {
				Module: Compiled.clone(),
				Disposition: String::from("kept"),
				Reason: String::from("already-selected"),
			});

			continue;
		}

		if let Some(First) =
			Importers.get(Compiled).and_then(|Set| Set.iter().next())
		{
			Verdicts.push(Verdict {
				Module: Compiled.clone(),
				Disposition: String::from("kept"),
				Reason: format!("imported-by:{First}"),
			});

			continue;
		}

		if let Some(First) =
			Mentions.get(Compiled).and_then(|Set| Set.iter().next())
		{
			Verdicts.push(Verdict {
				Module: Compiled.clone(),
				Disposition: String::from("kept"),
				Reason: format!("referenced-by:{First}"),
			});

			continue;
		}

		Verdicts.push(Verdict {
			Module: Compiled.clone(),
			Disposition: String::from("rust"),
			Reason: String::from("graph-unreachable-no-importer"),
		});
	}

	Verdicts
}

/// The opt-in build-time liveness selections for one compiled tree.
pub fn Fn(
	Out: &Path,

	Existing: &[Selection::DisableSelectionRow],
) -> Vec<Selection::DisableSelectionRow> {
	if !Enabled() {
		return Vec::new();
	}

	let Rows: Vec<Candidate> = Table::ROWS
		.iter()
		.map(|Each| {
			Candidate {
				Compiled: Each.Compiled.to_string(),
				Disposition: Each.Disposition.to_string(),
				Reason: Each.Reason.to_string(),
			}
		})
		.collect();

	let Verdicts = Guard(Out, &Rows, Existing);

	let mut Rusted = 0usize;

	let mut Kept = 0usize;

	let mut Selections: Vec<Selection::DisableSelectionRow> = Vec::new();

	for Verdict in &Verdicts {
		match Verdict.Disposition.as_str() {
			"rust" => {
				Rusted += 1;

				Selections.push(Selection::DisableSelectionRow {
					Subject: Subject::DisableSubjectEnum::Contribution(
						format!("ContributionLiveness:{}", Verdict.Module),
					),
					Module: Verdict.Module.clone(),
				});
			},

			_ => {
				Kept += 1;
			},
		}

		println!(
			"dce\t{}\t{}\t{}",
			Verdict.Disposition, Verdict.Module, Verdict.Reason
		);
	}

	println!(
		"dce\tsummary\trows={}\trust={}\tkept={}\tpolicy={}\tguard=compiled-importers",
		Verdicts.len(),
		Rusted,
		Kept,
		Table::POLICY
	);

	Selections
}
