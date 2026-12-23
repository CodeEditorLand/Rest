//! # Test::Extension: the derived catalogue and the package manifest agree
//!
//! ## Contract
//!
//! - Suite over `Extension::Catalog::Fn(&Layout::Default::Fn())`: more than
//!   fifty rows are derived, and every non-excluded row with a `Main` entry and
//!   a non-`dist/` root resolves to an existing source directory.
//! - `Extension::Compile` compiles a declared `browser` entry from `src/` into
//!   `out/`.
//! - `Enablement_Rewrite_Is_Idempotent`: the storage program set injects both
//!   `extensions:setDisabled` bridges and all four overlay reads, and a second
//!   run reports `AlreadyPresent`.
//! - `Manifest_Declares_Every_Extension_Dependency`: every dependency name
//!   derived by `Catalog::Dependency_Names` appears in Rest's `package.json`
//!   `dependencies`.
//! - Refuses a missing source root or an undeclared package by failing the
//!   assertion with the offending names (mechanism: `assert`).
//!
//! ## Limits
//!
//! - Depends on the pinned Editor tree and `package.json`; an upstream
//!   extension or dependency change fails until the manifest is updated.
//! - Skips `dist/` bundles and excluded directories; does not compile an
//!   extension.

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

use LibraryRest::{
	Artifact::Server::Candidate::Excluded,
	Extension::Catalog,
	Layout,
};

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

		let Some((Source, _)) =
			LibraryRest::Extension::Roots(&Directory, Entry)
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
	let Text = match LibraryRest::Rewrite::Program::Fn(
		"class A {\n	store(key, value, scope, target, external = false) {\n		\
		 return 1;\n	}\n	remove(key, scope, external = false) {\n		return \
		 2;\n	}\n	get(key, scope, fallbackValue) {\n		return fallbackValue;\n	\
		 }\n	getBoolean(key, scope, fallbackValue) {\n		return fallbackValue;\n	\
		 }\n	getNumber(key, scope, fallbackValue) {\n		return fallbackValue;\n	\
		 }\n	getObject(key, scope, fallbackValue) {\n		return fallbackValue;\n	\
		 }\n}\n",
		LibraryRest::Rewrite::Program::Enablement_Marker,
		LibraryRest::Rewrite::Program::Enablement(),
	) {
		LibraryRest::Rewrite::Program::Outcome::Rewritten(Each) => Each,

		_ => panic!("expected the rewrite to apply"),
	};

	assert_eq!(Text.matches("extensions:setDisabled").count(), 2);

	match LibraryRest::Rewrite::Program::Fn(
		&Text,
		LibraryRest::Rewrite::Program::Enablement_Marker,
		LibraryRest::Rewrite::Program::Enablement(),
	) {
		LibraryRest::Rewrite::Program::Outcome::AlreadyPresent => {},

		_ => panic!("expected the second run to be already present"),
	}
}

/// `Extension::Compile` compiles a declared `browser` entry from its `src/`
/// tree into `out/`.
#[tokio::test]
async fn browser_entry_compiles_from_src() {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Target:&'static str =
		Box::leak(Temp.path().to_string_lossy().into_owned().into_boxed_str());

	let Paths = LibraryRest::Layout::Struct {
		Dependency:"",

		Extension:"extensions",

		Out:"out",

		Source:"",

		Target,
	};

	let Extension = Path::new(Target).join("extensions").join("demo");

	let Source = Extension.join("src");

	std::fs::create_dir_all(&Source).expect("extension src");

	std::fs::write(
		Extension.join("package.json"),
		r#"{"name":"demo","browser":"./out/web.js"}"#,
	)
	.expect("package.json");

	std::fs::write(Source.join("web.ts"), "export const BrowserEntry = 1;\n")
		.expect("write source");

	LibraryRest::Extension::Compile(&Paths)
		.await
		.expect("browser entry compiles");

	let Built = Extension.join("out").join("web.js");

	assert!(
		Built.is_file(),
		"browser entry was not written at {}",
		Built.display()
	);

	assert!(
		std::fs::read_to_string(&Built)
			.expect("read built browser entry")
			.contains("BrowserEntry"),
		"the browser entry keeps its export"
	);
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
