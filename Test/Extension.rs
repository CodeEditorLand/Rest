//! # Test::Extension: the derived catalogue and the package manifest agree
//!
//! ## What this is
//!
//! Two gates over the built-in extension catalogue: every shipped extension
//! with a node entry has a source root the compiler can read, and the Rest
//! package manifest declares every runtime package those extensions import.
//!
//! ## Why it exists
//!
//! The catalogue is derived from the pinned manifests, so a new upstream
//! extension or a bumped dependency reaches the store without anyone editing a
//! list. These gates keep the two consumers honest: the compile step only
//! succeeds when the source root exists, and the package manifest gate fails
//! by name when a derived dependency is not declared.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::{Path, PathBuf};

use Rest::{Artifact::Server::Candidate::Excluded, Extension::Catalog, Layout};

/// Every shipped extension that declares a node entry has a source root.
#[test]
fn Every_Main_Entry_Has_A_Source_Root() {
	let Paths = Layout::Default::Fn();

	let Outcome = Catalog::Fn(&Paths);

	assert!(
		Outcome.Rows.len() > 50,
		"the pinned tree holds the built-in extensions, got {}",
		Outcome.Rows.len()
	);

	let Excluded = Excluded();

	let Root = Path::new(Paths.Dependency).join(Paths.Extension);

	let mut Checked = 0usize;

	let mut Missing:Vec<String> = Vec::new();

	for Row in &Outcome.Rows {
		if Excluded.iter().any(|Each| Each == &Row.Directory) {
			continue;
		}

		let Some(Entry) = &Row.Main else {
			continue;
		};

		let Directory = Root.join(&Row.Directory);

		let Some((Source, _)) = Rest::Extension::Roots(&Directory, Entry)
		else {
			// A `dist/` bundle is not a per-file compile.
			continue;
		};

		Checked += 1;

		if !Source.is_dir() {
			Missing.push(format!("{} ({})", Row.Directory, Entry));
		}
	}

	assert!(Checked > 0, "at least one extension declares an out/ entry");

	assert!(
		Missing.is_empty(),
		"extensions declare an out/ main with no src root: {:?}",
		Missing
	);
}

/// The enablement programs inject both bridges and are idempotent.
#[test]
fn Enablement_Rewrite_Is_Idempotent() {
	let Source = "class A {\n	store(key, value, scope, target, external = \
	              false) {\n		return 1;\n	}\n	remove(key, scope, external = \
	              false) {\n		return 2;\n	}\n}\n";

	let First = Rest::Rewrite::Programs::Fn(
		Source,
		Rest::Rewrite::Programs::Enablement_Marker,
		Rest::Rewrite::Programs::Enablement(),
	);

	let Text = match First {
		Rest::Rewrite::Programs::Outcome::Rewritten(Each) => Each,

		_ => panic!("expected the rewrite to apply"),
	};

	assert_eq!(Text.matches("extensions:setDisabled").count(), 2);

	match Rest::Rewrite::Programs::Fn(
		&Text,
		Rest::Rewrite::Programs::Enablement_Marker,
		Rest::Rewrite::Programs::Enablement(),
	) {
		Rest::Rewrite::Programs::Outcome::AlreadyPresent => {},

		_ => panic!("expected the second run to be already present"),
	}
}

/// The Rest package manifest declares every runtime package the shipped
/// extensions depend on.
#[test]
fn Manifest_Declares_Every_Extension_Dependency() {
	let Paths = Layout::Default::Fn();

	let Outcome = Catalog::Fn(&Paths);

	let Excluded = Excluded();

	let Names = Catalog::Dependency_Names(&Outcome.Rows, &Excluded);

	assert!(
		!Names.is_empty(),
		"the derived dependency set is empty - the catalogue read no manifests"
	);

	let Manifest =
		PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("package.json");

	let Raw = std::fs::read_to_string(&Manifest)
		.expect("Rest/package.json is readable");

	let Parsed:serde_json::Value =
		serde_json::from_str(&Raw).expect("Rest/package.json parses");

	let Declared = Parsed
		.get("dependencies")
		.and_then(|Each| Each.as_object())
		.expect("Rest/package.json declares dependencies");

	let Missing:Vec<&String> =
		Names.iter().filter(|Name| !Declared.contains_key(*Name)).collect();

	assert!(
		Missing.is_empty(),
		"Rest/package.json is missing {} derived extension dependencies: {:?}",
		Missing.len(),
		Missing
	);
}
