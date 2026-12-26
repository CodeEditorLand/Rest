//! # Test::Gate::Roots: which upstream test roots the stage compiles
//!
//! ## Contract
//!
//! - `Const`: the default root, `vs/base/test/common` — the DOM-free
//!   base/common batch of the original VS Code suite.
//! - `Fn() -> anyhow::Result<Vec<String>>`: reads `LandTestRoots`
//!   (comma-separated, trimmed, de-duplicated; `Const` when unset or blank) and
//!   refuses a root that is not a relative `vs/...` directory with a
//!   `test`/`tests` segment, no empty/`.`/`..` segment, no backslash and no
//!   colon.
//!
//! ## Limits
//!
//! - A root names a directory under `<Dependency>/<Source>`; it is not a glob
//!   and not a single file. A root that does not exist is refused later by
//!   `Stage::Run::Fn`, before any compile.
//! - Validation refuses only obviously unsafe roots; it does not prove the
//!   directory contains tests (the manifest count reports zero instead).
//!
//! Because: an environment variable selects what is compiled, so it must not
//! be able to name `..`, an absolute path, a drive, or product source outside
//! a test directory.

/// The default upstream test root: the DOM-free `base/common` batch.
pub const Const:&str = "vs/base/test/common";

/// The upstream test roots selected for this run.
pub fn Fn() -> anyhow::Result<Vec<String>> {

	let Raw = std::env::var("LandTestRoots").unwrap_or_default();

	let Selected = match Raw.trim().is_empty() {
		true => Const,

		false => Raw.trim(),
	};

	let mut Roots:Vec<String> = Vec::new();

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
			"LandTestRoots selected no test root; use comma-separated `vs/.../test/...` directories"
		));
	}

	Ok(Roots)
}

/// Refuses a root that is not a relative `vs/...` directory containing a test
/// segment. `pub(super)` so `Test::Gate::Tests` can exercise it directly.
pub(super) fn Validate(Root:&str) -> anyhow::Result<()> {

	let Segments:Vec<&str> = Root.split('/').collect();

	let Relative = Root.starts_with("vs/")

		&& !Root.contains('\\')

		&& !Root.contains(':')

		&& !Segments
			.iter()
			.any(|Each| Each.is_empty() || *Each == "." || *Each == "..")

		&& Segments.iter().any(|Each| *Each == "test" || *Each == "tests");

	if !Relative {
		return Err(anyhow::anyhow!(
			"LandTestRoots: refused root `{Root}`: expected a relative `vs/...` \
			 directory with a `test` or `tests` segment and no `..`"
		));
	}

	Ok(())
}
