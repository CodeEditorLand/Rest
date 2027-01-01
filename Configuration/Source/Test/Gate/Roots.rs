//! # Test::Gate::Roots: which upstream test roots the stage compiles
//!
//! ## Contract
//!
//! - `Const`: the default root, `vs/base/test/common` - the DOM-free
//!   base/common batch of the original VS Code suite.
//! - `All` / `Unit`: the canonical full-suite selector spellings. Setting
//!   `LandTestRoots=all` (or `unit`, trimmed and case-insensitive) expands to
//!   every `test`/`tests` directory under `<Source>/vs` that contains at least
//!   one file, including helper-only test directories and tests outside a layer
//!   directory (`vs/sessions/test/web.test.ts`). Nested test directories are
//!   pruned because their ancestor root covers them. The expansion is sorted
//!   byte-wise and de-duplicated.
//! - `Fn() -> anyhow::Result<Vec<String>>`: reads `LandTestRoots`; unset or
//!   blank yields `Const`; a full selector yields `[All]`; otherwise it parses
//!   a comma-separated, trimmed, de-duplicated list of explicit roots and
//!   refuses a root that is not a relative `vs/...` directory with a
//!   `test`/`tests` segment, no empty/`.`/`..` segment, no backslash and no
//!   colon.
//! - `Resolve(<Source>, <Selected>) -> anyhow::Result<Vec<String>>`: expands
//!   `[All]` through `Discover(<Source>)` and returns explicit roots unchanged.
//! - `MUST NOT` treat `all`/`unit` as a directory or mix a selector with
//!   explicit roots: a selector is recognised only as the whole trimmed value,
//!   so `all,vs/base/test/common` is refused by `Validate`.
//!
//! ## Limits
//!
//! - A root names a directory under `<Dependency>/<Source>`; it is not a glob
//!   and not a single file. A root that does not exist is refused later by
//!   `Stage::Run::Fn`, before any compile.
//! - `Discover` selects every `test`/`tests` directory with at least one file,
//!   including helper-only and fixture-only directories (`platform/test`,
//!   `platform/clipboard/test`, `sessions/services/canvas/test` hold helpers
//!   imported by unit tests). It does not inspect whether a directory holds a
//!   `*.test.ts`; `Stage::Manifest` lists only compiled `*.test.ts` modules.
//! - Validation refuses only obviously unsafe roots; it does not prove the
//!   directory contains tests (the manifest count reports zero instead).
//!
//! Because: an environment variable selects what is compiled, so it must not
//! be able to name `..`, an absolute path, a drive, or product source outside
//! a test directory; and the full suite must include helper-only test
//! directories that the unit runner never lists as tests themselves.

/// The default upstream test root: the DOM-free `base/common` batch.
pub const Const: &str = "vs/base/test/common";

/// The canonical full-suite selector: every upstream test directory.
pub const All: &str = "all";

/// The alias of `All` accepted for readability.
pub const Unit: &str = "unit";

/// The upstream test roots selected for this run.
pub fn Fn() -> anyhow::Result<Vec<String>> {
	let Raw =
		Hosted::Environment::Read::String("LandTestRoots").unwrap_or_default();

	Parse(&Raw)
}

/// Parse one `LandTestRoots` value without reading the process environment.
/// `pub(super)` so `Test::Gate::Tests` can exercise it directly.
pub(super) fn Parse(Raw: &str) -> anyhow::Result<Vec<String>> {
	let Selected = match Raw.trim().is_empty() {
		true => Const,

		false => Raw.trim(),
	};

	let Lower = Selected.to_ascii_lowercase();

	if Lower == All || Lower == Unit {
		return Ok(vec![All.to_string()]);
	}

	let mut Roots: Vec<String> = Vec::new();

	for Each in Selected.split(',') {
		let Root = Each.trim().trim_end_matches('/');

		if Root.is_empty() {
			continue;
		}

		Validate(Root)?;

		if !Roots.iter().any(|Seen| Seen == Root) {
			Roots.push(Root.to_string());
		}
	}

	if Roots.is_empty() {
		return Err(anyhow::anyhow!(
			"LandTestRoots selected no test root; use comma-separated `vs/.../test/...` directories or `all`/`unit`"
		));
	}

	Ok(Roots)
}

/// Whether the selection is the full-suite selector.
pub fn Is_Full(Selected: &[String]) -> bool {
	Selected.len() == 1 && Selected[0].eq_ignore_ascii_case(All)
}

/// Resolve a selection against the upstream source root: `[All]` expands to
/// every test directory under `<Source>/vs`; explicit roots are returned as-is.
pub fn Resolve(
	Source: &str,

	Selected: &[String],
) -> anyhow::Result<Vec<String>> {
	match Is_Full(Selected) {
		true => Discover(Source),

		false => Ok(Selected.to_vec()),
	}
}

/// Discover every `test`/`tests` directory under `<Source>/vs` that contains at
/// least one file, pruned to the shallowest test directory and sorted
/// byte-wise. `pub(super)` so the gate tests can exercise it on a fixture tree.
pub(super) fn Discover(Source: &str) -> anyhow::Result<Vec<String>> {
	let Root = std::path::Path::new(Source).join("vs");

	if !Root.is_dir() {
		return Err(anyhow::anyhow!(
			"LandTestRoots=all: upstream source root missing at {}",
			Root.display()
		));
	}

	let mut Found: Vec<String> = Vec::new();

	for Each in walkdir::WalkDir::new(&Root)
		.into_iter()
		.filter_entry(|Entry| Entry.file_name() != "node_modules")
	{
		let Ok(Entry) = Each else {
			continue;
		};

		if !Entry.file_type().is_dir() {
			continue;
		}

		let Name = Entry.file_name().to_string_lossy();

		if Name != "test" && Name != "tests" {
			continue;
		}

		let Ok(Relative) = Entry.path().strip_prefix(Source) else {
			continue;
		};

		let Text = Relative.to_string_lossy().replace('\\', "/");

		let Segments: Vec<&str> = Text.split('/').collect();

		let Some(Index) = Segments
			.iter()
			.position(|Each| *Each == "test" || *Each == "tests")
		else {
			continue;
		};

		// Keep only the shallowest test directory: a nested `test` below an
		// already-selected root is covered by that ancestor root.
		if Index + 1 != Segments.len() {
			continue;
		}

		let mut Has_File = false;

		for Inner in walkdir::WalkDir::new(Entry.path())
			.into_iter()
			.filter_entry(|Inner| Inner.file_name() != "node_modules")
		{
			if let Ok(Inner) = Inner {
				if Inner.file_type().is_file() {
					Has_File = true;

					break;
				}
			}
		}

		if !Has_File {
			continue;
		}

		Validate(&Text)?;

		Found.push(Text);
	}

	Found.sort();

	Found.dedup();

	if Found.is_empty() {
		return Err(anyhow::anyhow!(
			"LandTestRoots=all: no test directory found under {}",
			Root.display()
		));
	}

	Ok(Found)
}

/// Refuses a root that is not a relative `vs/...` directory containing a test
/// segment. `pub(super)` so `Test::Gate::Tests` can exercise it directly.
pub(super) fn Validate(Root: &str) -> anyhow::Result<()> {
	let Segments: Vec<&str> = Root.split('/').collect();

	if !(Root.starts_with("vs/")
		&& !Root.contains('\\')
		&& !Root.contains(':')
		&& !Segments
			.iter()
			.any(|Each| Each.is_empty() || *Each == "." || *Each == "..")
		&& Segments.iter().any(|Each| *Each == "test" || *Each == "tests"))
	{
		return Err(anyhow::anyhow!(
			"LandTestRoots: refused root `{Root}`: expected a relative `vs/...` \
			 directory with a `test` or `tests` segment and no `..`"
		));
	}

	Ok(())
}
