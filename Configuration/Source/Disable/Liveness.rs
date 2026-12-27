//! # Disable::Liveness: build-time DCE driven by the derived contribution liveness table
//!
//! ## Contract
//!
//! - `Enabled() -> bool`: opt-in gate read from `LAND_CONTRIBUTION_DCE` (`1`,
//!   `true` or `on`, case-insensitive). Unset or any other value keeps the
//!   legacy path unchanged: no selections and no log lines.
//! - `Fn(Out, Existing) -> Vec<Selection::Struct>`: when enabled, evaluates the
//!   generated `ContributionLiveness` table
//!   (`Configuration/Generated/ContributionLiveness.rs`, emitted by `Maintain
//!   ContributionGraph Emit`, pinned in the graph certificate) and returns one
//!   `Selection::Struct` per module that survives every guard.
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
//!
//! ## Limits
//!
//! - The contribution graph only walks `workbench.common/desktop/web.main.ts`.
//!   A `High` candidate can still be reachable from the sessions window, the
//!   extension host, the standalone editor or the browser/electron boot
//!   entries. The compiled-tree importer guard is the authority that keeps such
//!   modules; in the current tree every one of the 120 `High` candidates has an
//!   importer, so the opt-in pass blanks none until the graph walks every
//!   shipped entry.
//! - The guard is textual over compiled `.js`: relative static `import`/
//!   `export ... from`, literal dynamic `import("...")`, literal
//!   `require("...")` and substring mentions of the module stem or basename. A
//!   module loaded only through a computed specifier with no textual trace
//!   would not be seen.
//! - `Disable::Fn` replaces the module body with `Disable::Body`; this pass
//!   never deletes files.
//! - The guard scans the whole compiled tree once per build only when enabled
//!   (about 100 MB / 7,750 files in the current tree).

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};

use regex::Regex;

use super::{Retained, Selection, Subject};

#[path = "../../Generated/ContributionLiveness.rs"]
pub mod Table;

/// The environment variable that opts a build into liveness-driven DCE.
pub const Environment:&str = "LAND_CONTRIBUTION_DCE";

/// Whether the opt-in liveness-driven DCE pass is enabled for this build.
pub fn Enabled() -> bool {
	match std::env::var(Environment) {
		Ok(Value) => {
			matches!(
				Value.trim().to_ascii_lowercase().as_str(),
				"1" | "true" | "on"
			)
		},

		Err(_) => false,
	}
}

/// One table row handed to the compiled-tree guard.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Candidate {
	/// Compiled `.js` locator, relative to the compiled tree root.
	pub Compiled:String,

	/// Graph disposition (`Candidate` or `Kept`).
	pub Disposition:String,

	/// Graph reason.
	pub Reason:String,
}

/// What the guard decided for one table row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Verdict {
	/// Compiled `.js` locator.
	pub Module:String,

	/// `rust` (blank the module) or `kept`.
	pub Disposition:String,

	/// Stable kebab-case reason, naming the first importer when kept.
	pub Reason:String,
}

/// Patterns over compiled `.js` text: static import/export-from, literal
/// dynamic import and literal `require`.
fn Patterns() -> Option<(Regex, Regex, Regex)> {
	let Static = Regex::new(
		r#"(?s)(?:import|export)\s+(?:[^'";]*?\s+from\s+)?['"]([^'"]+)['"]"#,
	)
	.ok()?;

	let Dynamic = Regex::new(r#"import\(\s*['"]([^'"]+)['"]\s*\)"#).ok()?;

	let Require = Regex::new(r#"require\(\s*['"]([^'"]+)['"]\s*\)"#).ok()?;

	Some((Static, Dynamic, Require))
}

/// Resolve a relative specifier from `From` against the candidate locators.
fn Resolve(From:&str, Spec:&str, Known:&BTreeSet<String>) -> Option<String> {
	if !Spec.starts_with('.') {
		return None;
	}

	let Parent = From.rsplit_once('/').map(|(Dir, _)| Dir).unwrap_or("");

	let mut Segments:Vec<&str> =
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
fn Compiled_Files(Out:&Path) -> Vec<(String, PathBuf)> {
	let mut Files:Vec<(String, PathBuf)> = Vec::new();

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

		let Relative = Hosted::Path::Slash::Fn(&Relative.to_string_lossy());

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
	Out:&Path,

	Rows:&[Candidate],

	Existing:&[Selection::Struct],
) -> Vec<Verdict> {
	let mut Selected:BTreeMap<String, &Candidate> = BTreeMap::new();

	for Row in Rows {
		if Row.Compiled.is_empty() {
			continue;
		}

		Selected.entry(Row.Compiled.clone()).or_insert(Row);
	}

	if Selected.is_empty() {
		return Vec::new();
	}

	let Known:BTreeSet<String> = Selected.keys().cloned().collect();

	let Files = Compiled_Files(Out);

	let Regexes = Patterns();

	let mut Importers:BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

	if let Some((Static, Dynamic, Require)) = &Regexes {
		for (Relative, Path) in &Files {
			let Ok(Text) = std::fs::read_to_string(Path) else {
				continue;
			};

			for Captures in Static
				.captures_iter(&Text)
				.chain(Dynamic.captures_iter(&Text))
				.chain(Require.captures_iter(&Text))
			{
				let Some(Spec) = Captures.get(1) else {
					continue;
				};

				let Some(Target) = Resolve(Relative, Spec.as_str(), &Known)
				else {
					continue;
				};

				if &Target != Relative {
					Importers
						.entry(Target)
						.or_default()
						.insert(Relative.clone());
				}
			}
		}
	}

	// Textual mentions are only needed for rows no compiled import reaches.
	let Unimported:Vec<(String, String, String)> = Selected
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

	let mut Mentions:BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

	if !Unimported.is_empty() {
		for (Relative, Path) in &Files {
			let Ok(Text) = std::fs::read_to_string(Path) else {
				continue;
			};

			for (Compiled, Stem, Base) in &Unimported {
				if Compiled == Relative {
					continue;
				}

				let Named = Text.contains(Stem.as_str())
					|| (Base.len() >= 8 && Text.contains(Base.as_str()));

				if Named {
					Mentions
						.entry(Compiled.clone())
						.or_default()
						.insert(Relative.clone());
				}
			}
		}
	}

	let mut Verdicts:Vec<Verdict> = Vec::new();

	for (Compiled, Row) in &Selected {
		if Row.Disposition != "Candidate" {
			Verdicts.push(Verdict {
				Module:Compiled.clone(),
				Disposition:String::from("kept"),
				Reason:Row.Reason.clone(),
			});

			continue;
		}

		if !Out.join(Compiled).is_file() {
			Verdicts.push(Verdict {
				Module:Compiled.clone(),
				Disposition:String::from("kept"),
				Reason:String::from("not-compiled"),
			});

			continue;
		}

		let Probe = Selection::Struct {
			Subject:Subject::Enum::Contribution(format!(
				"ContributionLiveness:{Compiled}"
			)),
			Module:Compiled.clone(),
		};

		if Retained::Fn(&Probe) {
			Verdicts.push(Verdict {
				Module:Compiled.clone(),
				Disposition:String::from("kept"),
				Reason:String::from("retained-service"),
			});

			continue;
		}

		let Already = !matches!(
			crate::Disable::Fn::Fn(Existing, Compiled, ""),
			crate::Disable::Outcome::Enum::NotOwned
		);

		if Already {
			Verdicts.push(Verdict {
				Module:Compiled.clone(),
				Disposition:String::from("kept"),
				Reason:String::from("already-selected"),
			});

			continue;
		}

		if let Some(First) =
			Importers.get(Compiled).and_then(|Set| Set.iter().next())
		{
			Verdicts.push(Verdict {
				Module:Compiled.clone(),
				Disposition:String::from("kept"),
				Reason:format!("imported-by:{First}"),
			});

			continue;
		}

		if let Some(First) =
			Mentions.get(Compiled).and_then(|Set| Set.iter().next())
		{
			Verdicts.push(Verdict {
				Module:Compiled.clone(),
				Disposition:String::from("kept"),
				Reason:format!("referenced-by:{First}"),
			});

			continue;
		}

		Verdicts.push(Verdict {
			Module:Compiled.clone(),
			Disposition:String::from("rust"),
			Reason:String::from("graph-unreachable-no-importer"),
		});
	}

	if Regexes.is_none() {
		// Without its patterns the guard cannot prove any module unused.
		for Verdict in &mut Verdicts {
			if Verdict.Disposition == "rust" {
				Verdict.Disposition = String::from("kept");

				Verdict.Reason = String::from("guard-patterns-unavailable");
			}
		}
	}

	Verdicts
}

/// The opt-in build-time liveness selections for one compiled tree.
pub fn Fn(Out:&Path, Existing:&[Selection::Struct]) -> Vec<Selection::Struct> {
	if !Enabled() {
		return Vec::new();
	}

	let Rows:Vec<Candidate> = Table::ROWS
		.iter()
		.map(|Each| {
			Candidate {
				Compiled:Each.Compiled.to_string(),
				Disposition:Each.Disposition.to_string(),
				Reason:Each.Reason.to_string(),
			}
		})
		.collect();

	let Verdicts = Guard(Out, &Rows, Existing);

	let mut Rusted = 0usize;

	let mut Kept = 0usize;

	let mut Selections:Vec<Selection::Struct> = Vec::new();

	for Verdict in &Verdicts {
		match Verdict.Disposition.as_str() {
			"rust" => {
				Rusted += 1;

				Selections.push(Selection::Struct {
					Subject:Subject::Enum::Contribution(format!(
						"ContributionLiveness:{}",
						Verdict.Module
					)),
					Module:Verdict.Module.clone(),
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
