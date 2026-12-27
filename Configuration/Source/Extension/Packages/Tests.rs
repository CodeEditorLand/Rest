use std::{
	path::{Path, PathBuf},
	sync::{Mutex, MutexGuard},
};

use super::*;
use crate::Compiler::BuildCache::Cache as Rest_Cache;

/// Serialises the working-directory switch: package resolution walks from the
/// process current directory, so one fixture at a time owns it.
static CWD:Mutex<()> = Mutex::new(());

/// Restores the process working directory when the test ends or unwinds.
struct WorkingDirectory {
	Previous:PathBuf,

	_Lock:MutexGuard<'static, ()>,
}

impl Drop for WorkingDirectory {
	fn drop(&mut self) { let _ = std::env::set_current_dir(&self.Previous); }
}

/// Write one fixture file, creating its parent directories.
fn Write(At:&Path, Text:&str) {
	if let Some(Parent) = At.parent() {
		std::fs::create_dir_all(Parent).expect("fixture parent");
	}

	std::fs::write(At, Text).expect("fixture file");
}

/// One unconstrained requirement for a fixture package.
fn Need(Name:&str) -> crate::Modules::Place::Requirement {
	crate::Modules::Place::Requirement {
		Name:Name.to_string(),

		Range:String::from("*"),

		Scope:None,
	}
}

/// One isolated workspace, staging target and explicit cache context.
struct Fixture {
	_Dir:tempfile::TempDir,

	Root:PathBuf,

	Work:PathBuf,

	Target:PathBuf,

	Cache:PathBuf,

	Context:Rest_Cache::Context,
}

impl Fixture {
	fn New() -> Self {
		let Dir = tempfile::tempdir().expect("tempdir");

		let Root = Dir.path().to_path_buf();

		let Work = Root.join("work");

		let Target = Root.join("target");

		let Cache = Root.join("cache");

		let NodeModules = Work.join("node_modules");

		// Direct dependency with runtime, excluded and optional files.
		Write(
			&NodeModules.join("pkg-a/package.json"),
			r#"{"name":"pkg-a","version":"1.0.0","dependencies":{"pkg-b":"1.0.0"},"optionalDependencies":{"opt-host":"1.0.0","opt-other":"1.0.0","opt-absent":"1.0.0"}}"#,
		);

		Write(
			&NodeModules.join("pkg-a/index.js"),
			"module.exports = require('pkg-b');\n",
		);

		Write(
			&NodeModules.join("pkg-a/index.d.ts"),
			"export const A: number;\n",
		);

		Write(&NodeModules.join("pkg-a/index.js.map"), "{}\n");

		Write(&NodeModules.join("pkg-a/sub/util.js"), "exports.Helper = 2;\n");

		Write(
			&NodeModules.join("pkg-a/nested/node_modules/inner/index.js"),
			"exports.Inner = 3;\n",
		);

		// Transitive dependency with a kept native asset directory.
		Write(
			&NodeModules.join("pkg-b/package.json"),
			r#"{"name":"pkg-b","version":"1.0.0"}"#,
		);

		Write(&NodeModules.join("pkg-b/dist/b.js"), "exports.B = 1;\n");

		Write(&NodeModules.join("pkg-b/prebuilds/host/host.bin"), "native");

		// A second installed version of `shared` only in the pnpm virtual
		// store, beside `pkg-c` which declares the older compatible range.
		Write(
			&NodeModules.join("shared/package.json"),
			r#"{"name":"shared","version":"3.0.0"}"#,
		);

		Write(&NodeModules.join("shared/index.js"), "exports.Shared = 3;\n");

		Write(
			&NodeModules.join("pkg-c/package.json"),
			r#"{"name":"pkg-c","version":"1.0.0","dependencies":{"shared":"^1.0.0"}}"#,
		);

		Write(&NodeModules.join("pkg-c/index.js"), "exports.C = 1;\n");

		Write(
			&NodeModules
				.join(".pnpm/shared@1.5.0/node_modules/shared/package.json"),
			r#"{"name":"shared","version":"1.5.0"}"#,
		);

		Write(
			&NodeModules
				.join(".pnpm/shared@1.5.0/node_modules/shared/index.js"),
			"exports.Shared = 1;\n",
		);

		// A scoped extension conflicting with the hoisted `scoped-lib`.
		Write(
			&NodeModules.join("scoped-lib/package.json"),
			r#"{"name":"scoped-lib","version":"2.1.0"}"#,
		);

		Write(
			&NodeModules.join("scoped-lib/index.js"),
			"exports.Scoped = 2;\n",
		);

		Write(
			&NodeModules.join(
				".pnpm/scoped-lib@1.5.0/node_modules/scoped-lib/package.json",
			),
			r#"{"name":"scoped-lib","version":"1.5.0"}"#,
		);

		Write(
			&NodeModules.join(
				".pnpm/scoped-lib@1.5.0/node_modules/scoped-lib/index.js",
			),
			"exports.Scoped = 1;\n",
		);

		// Host-compatible optional dependency: placed.
		Write(
			&NodeModules.join("opt-host/package.json"),
			r#"{"name":"opt-host","version":"1.0.0"}"#,
		);

		Write(&NodeModules.join("opt-host/index.js"), "exports.Opt = 1;\n");

		// Optional dependency for another platform: skipped.
		Write(
			&NodeModules.join("opt-other/package.json"),
			r#"{"name":"opt-other","version":"1.0.0","os":["not-a-real-os"]}"#,
		);

		Write(&NodeModules.join("opt-other/index.js"), "exports.Other = 1;\n");

		// `opt-absent` is intentionally not created.
		std::fs::create_dir_all(&Target).expect("target");

		let Context = Rest_Cache::Context::Explicit(&Cache, &Target);

		Self { _Dir:Dir, Root, Work, Target, Cache, Context }
	}

	fn Destination(&self) -> PathBuf {
		self.Target.join("extensions").join("node_modules")
	}

	fn Extensions(&self) -> PathBuf { self.Target.join("extensions") }

	/// Own the process working directory for one fixture's placement calls.
	fn Enter(&self) -> WorkingDirectory {
		let Lock = CWD.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

		let Previous = std::env::current_dir().expect("cwd");

		std::env::set_current_dir(&self.Work).expect("cwd switches to fixture");

		WorkingDirectory { Previous, _Lock:Lock }
	}

	/// Run the cached placement against this fixture's explicit context.
	fn Place(
		&self,

		Requirements:&[crate::Modules::Place::Requirement],

		Aliases:&[(String, String)],
	) {
		let _Guard = self.Enter();

		super::Place(
			Requirements,
			&self.Extensions(),
			Aliases,
			Some(&self.Context),
		)
		.expect("placement");
	}
}

#[test]
fn Miss_Then_Hit_Then_Source_Change_Miss() {
	let F = Fixture::New();

	let Requirements = vec![Need("pkg-a")];

	let Destination = F.Destination();

	F.Place(&Requirements, &[]);

	let Index = Destination.join("pkg-a/index.js");

	assert_eq!(
		std::fs::read(&Index).expect("placed index"),
		b"module.exports = require('pkg-b');\n"
	);

	assert!(Destination.join("pkg-a/sub/util.js").is_file());

	assert!(Destination.join("pkg-b/dist/b.js").is_file());

	assert!(Destination.join("pkg-b/prebuilds/host/host.bin").is_file());

	assert!(Destination.join("opt-host/index.js").is_file());

	assert!(
		!Destination.join("pkg-a/index.d.ts").exists(),
		"type declarations are excluded from placement"
	);

	assert!(
		!Destination.join("pkg-a/index.js.map").exists(),
		"source maps are excluded from placement"
	);

	assert!(
		!Destination.join("pkg-a/nested/node_modules/inner/index.js").exists(),
		"nested node_modules are excluded from placement"
	);

	assert!(
		!Destination.join("opt-other").exists(),
		"an optional dependency for another platform is skipped"
	);

	assert!(
		!Destination.join("opt-absent").exists(),
		"an absent optional dependency is skipped"
	);

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 1);

	assert_eq!(Stats.Hits, 0);

	assert_eq!(Stats.Repairs, 0);

	// Unchanged sources, names, aliases and generator with verified placed
	// files: a hit skips resolution and copying and does not rewrite a file.
	let Modified = std::fs::metadata(&Index)
		.expect("index metadata")
		.modified()
		.expect("index mtime");

	F.Place(&Requirements, &[]);

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Hits, 1);

	assert_eq!(Stats.Misses, 1);

	assert_eq!(Stats.Repairs, 0);

	assert_eq!(
		std::fs::metadata(&Index)
			.expect("index metadata")
			.modified()
			.expect("index mtime"),
		Modified,
		"hit leaves placed files untouched"
	);

	// A changed source file invalidates the input fingerprint and places again.
	let Changed = "module.exports = 2; // longer than the original\n";

	std::fs::write(F.Work.join("node_modules/pkg-a/index.js"), Changed)
		.expect("rewrite source");

	F.Place(&Requirements, &[]);

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 2);

	assert_eq!(Stats.Hits, 1);

	assert_eq!(Stats.Repairs, 0);

	assert_eq!(
		std::fs::read(&Index).expect("changed index"),
		Changed.as_bytes()
	);
}

#[test]
fn Missing_Or_Altered_Output_Repairs_From_Tree_Object() {
	let F = Fixture::New();

	let Requirements = vec![Need("pkg-a")];

	let Destination = F.Destination();

	F.Place(&Requirements, &[]);

	let Index = Destination.join("pkg-a/index.js");

	let Original = std::fs::read(&Index).expect("original index");

	std::fs::remove_file(&Index).expect("remove index");

	F.Place(&Requirements, &[]);

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 1);

	assert_eq!(Stats.Repairs, 1);

	assert_eq!(Stats.Hits, 0);

	assert_eq!(std::fs::read(&Index).expect("restored index"), Original);

	// Same length, different bytes: the content digest still detects it.
	let Altered = b"module.exports = require('pkg-a');\n";

	assert_eq!(Altered.len(), Original.len());

	std::fs::write(&Index, Altered).expect("alter index");

	F.Place(&Requirements, &[]);

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 1);

	assert_eq!(Stats.Repairs, 2);

	assert_eq!(Stats.Hits, 0);

	assert_eq!(std::fs::read(&Index).expect("repaired index"), Original);

	F.Place(&Requirements, &[]);

	assert_eq!(F.Context.Stats().Hits, 1);
}

#[test]
fn AliasIsHonouredAndPartOfTheKey() {
	let F = Fixture::New();

	let Requirements = vec![Need("pkg-a")];

	let Aliases = vec![("pkg-b".to_string(), "shared-b".to_string())];

	let Destination = F.Destination();

	F.Place(&Requirements, &Aliases);

	assert!(Destination.join("shared-b/dist/b.js").is_file());

	assert!(
		!Destination.join("pkg-b").exists(),
		"the alias replaces the package name in the destination"
	);

	assert_eq!(F.Context.Stats().Misses, 1);

	F.Place(&Requirements, &Aliases);

	assert_eq!(F.Context.Stats().Hits, 1);

	// A different alias set is a different key and places again.
	let Other = vec![("pkg-b".to_string(), "other-b".to_string())];

	F.Place(&Requirements, &Other);

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 2);

	assert_eq!(Stats.Hits, 1);

	assert!(Destination.join("other-b/dist/b.js").is_file());
}

#[test]
fn TypeScriptAliasPlacesRealCompilerWithRuntimeLibs() {
	let F = Fixture::New();

	let Modules = F.Work.join("node_modules");

	// A thin re-export facade like `@typescript/typescript6@6.0.2`: its main
	// module only forwards to its single npm-aliased dependency.
	Write(
		&Modules.join("@typescript/typescript6/package.json"),
		r#"{"name":"@typescript/typescript6","version":"6.0.2","main":"./lib/typescript.js","dependencies":{"@typescript/old":"npm:typescript@^6"}}"#,
	);

	Write(
		&Modules.join("@typescript/typescript6/lib/typescript.js"),
		"module.exports = require(\"@typescript/old\");\n",
	);

	// The real classic TypeScript distribution the facade forwards to.
	Write(
		&Modules.join("@typescript/old/package.json"),
		r#"{"name":"typescript","version":"6.0.3","main":"./lib/typescript.js"}"#,
	);

	Write(
		&Modules.join("@typescript/old/lib/typescript.js"),
		"exports.version = \"6.0.3\";\n",
	);

	Write(
		&Modules.join("@typescript/old/lib/tsserver.js"),
		"// bundled tsserver entry\n",
	);

	Write(
		&Modules.join("@typescript/old/lib/lib.es2020.full.d.ts"),
		"/// <reference lib=\"es2020\" />\n",
	);

	let Requirements = vec![Need("@typescript/typescript6")];

	let Aliases =
		vec![("@typescript/typescript6".to_string(), "typescript".to_string())];

	let Destination = F.Destination();

	F.Place(&Requirements, &Aliases);

	assert!(
		Destination.join("typescript/lib/tsserver.js").is_file(),
		"the real compiler is placed under the alias name"
	);

	assert!(
		Destination.join("typescript/lib/lib.es2020.full.d.ts").is_file(),
		"TypeScript runtime library declarations are kept during placement"
	);

	assert!(
		!Destination.join("@typescript/old").exists(),
		"the facade's real dependency is placed once under the alias name"
	);

	assert!(
		!Destination.join("pkg-a/index.d.ts").exists(),
		"ordinary packages still drop compile-time-only declarations"
	);

	assert_eq!(F.Context.Stats().Misses, 1);

	// The cached tree includes the runtime declarations and is reusable.
	F.Place(&Requirements, &Aliases);

	assert_eq!(F.Context.Stats().Hits, 1);
}

#[test]
fn MissingRequiredDependencyStaysOnUncachedPath() {
	let F = Fixture::New();

	let Requirements = vec![Need("absent-pkg")];

	F.Place(&Requirements, &[]);

	F.Place(&Requirements, &[]);

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 0);

	assert_eq!(Stats.Hits, 0);

	assert_eq!(Stats.Repairs, 0);

	assert!(
		!F.Cache.join("manifest.tsv").exists(),
		"an unkeyable placement records no row"
	);
}

#[test]
fn CorruptTreeObjectPlacesAgainAndReplacesIt() {
	let F = Fixture::New();

	let Requirements = vec![Need("pkg-a")];

	let Destination = F.Destination();

	F.Place(&Requirements, &[]);

	let Index = Destination.join("pkg-a/index.js");

	let Original = std::fs::read(&Index).expect("original index");

	// Corrupt the only tree object, then remove a placed file: repair is not
	// possible, so the existing placement path runs and records a fresh object.
	let Object = std::fs::read_dir(F.Cache.join("objects"))
		.expect("objects directory")
		.flatten()
		.map(|Entry| Entry.path())
		.find(|Path| {
			Path.extension().and_then(|Each| Each.to_str()) == Some("js")
		})
		.expect("tree object");

	std::fs::write(&Object, b"corrupt").expect("corrupt object");

	std::fs::remove_file(&Index).expect("remove index");

	F.Place(&Requirements, &[]);

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 1);

	assert_eq!(Stats.Repairs, 1);

	assert_eq!(Stats.Hits, 0);

	assert_eq!(std::fs::read(&Index).expect("replaced index"), Original);

	F.Place(&Requirements, &[]);

	assert_eq!(F.Context.Stats().Hits, 1);
}

#[test]
fn NewTargetRestoresPlacedTreeWithoutPlacing() {
	let F = Fixture::New();

	let Requirements = vec![Need("pkg-a")];

	F.Place(&Requirements, &[]);

	assert_eq!(F.Context.Stats().Misses, 1);

	// Same cache and sources, a fresh staging target: the key is relative to
	// the target, so the verified tree object restores every placed file.
	let Target_B = F.Root.join("target-b");

	std::fs::create_dir_all(&Target_B).expect("target-b");

	let Context_B = Rest_Cache::Context::Explicit(&F.Cache, &Target_B);

	let Extensions_B = Target_B.join("extensions");

	let Destination_B = Extensions_B.join("node_modules");

	std::fs::create_dir_all(&Extensions_B).expect("extensions-b");

	{
		let _Guard = F.Enter();

		super::Place(&Requirements, &Extensions_B, &[], Some(&Context_B))
			.expect("placement b");
	}

	let Stats = Context_B.Stats();

	assert_eq!(Stats.Misses, 0);

	assert_eq!(Stats.Repairs, 1);

	assert_eq!(Stats.Hits, 0);

	assert_eq!(
		std::fs::read(Destination_B.join("pkg-a/index.js"))
			.expect("restored index b"),
		b"module.exports = require('pkg-b');\n"
	);

	assert!(Destination_B.join("opt-host/index.js").is_file());
}

#[test]
fn StrayDestinationFilesAreLeftUntouchedAndNotArchived() {
	let F = Fixture::New();

	let Requirements = vec![Need("pkg-a")];

	let Destination = F.Destination();

	F.Place(&Requirements, &[]);

	let Stray = Destination.join("pkg-a/stray.txt");

	std::fs::write(&Stray, b"stray").expect("stray");

	let Stale = Destination.join("stale-package/package.json");

	Write(&Stale, "{}");

	// Extras are not expected outputs: the verified placed files still hit.
	F.Place(&Requirements, &[]);

	assert_eq!(F.Context.Stats().Hits, 1);

	assert_eq!(std::fs::read(&Stray).expect("stray kept"), b"stray");

	assert!(Stale.is_file());

	// A repair restores only the expected file and leaves the extras alone.
	let Index = Destination.join("pkg-a/index.js");

	let Original = std::fs::read(&Index).expect("original index");

	std::fs::remove_file(&Index).expect("remove index");

	std::fs::write(&Stray, b"changed stray").expect("alter stray");

	F.Place(&Requirements, &[]);

	assert_eq!(std::fs::read(&Index).expect("restored index"), Original);

	assert_eq!(std::fs::read(&Stray).expect("stray kept"), b"changed stray");

	assert_eq!(F.Context.Stats().Repairs, 1);
}

#[test]
fn DefaultPathWithoutContextPlacesAndRecordsNothing() {
	let F = Fixture::New();

	let Requirements = vec![Need("pkg-a")];

	let Destination = F.Destination();

	{
		let _Guard = F.Enter();

		super::Place(&Requirements, &F.Extensions(), &[], None)
			.expect("uncached placement");
	}

	assert!(Destination.join("pkg-b/dist/b.js").is_file());

	assert!(
		!Destination.join("pkg-a/index.d.ts").exists(),
		"the default path keeps the existing exclusions"
	);

	assert!(
		!F.Cache.join("manifest.tsv").exists(),
		"the default path never writes the cache"
	);

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Hits, 0);

	assert_eq!(Stats.Misses, 0);

	assert_eq!(Stats.Repairs, 0);
}

#[test]
fn NestedCompatibleVersionIsPlacedCachedAndRepaired() {
	let F = Fixture::New();

	let Requirements = vec![
		Need("pkg-c"),
		crate::Modules::Place::Requirement {
			Name:"shared".to_string(),

			Range:"^3.0.0".to_string(),

			Scope:None,
		},
	];

	let Destination = F.Destination();

	F.Place(&Requirements, &[]);

	let Hoisted = Destination.join("shared/index.js");

	let Nested = Destination.join("pkg-c/node_modules/shared/index.js");

	assert_eq!(
		std::fs::read(&Hoisted).expect("hoisted shared"),
		b"exports.Shared = 3;\n",
		"the top-level requirement keeps the compatible hoisted version"
	);

	assert_eq!(
		std::fs::read(&Nested).expect("nested shared"),
		b"exports.Shared = 1;\n",
		"the requiring package gets its own compatible version nested"
	);

	assert_eq!(F.Context.Stats().Misses, 1);

	// The nested copy is part of the cached tree: removing it is repaired
	// from the archive instead of being left missing.
	std::fs::remove_file(&Nested).expect("remove nested shared");

	F.Place(&Requirements, &[]);

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Repairs, 1);

	assert_eq!(
		std::fs::read(&Nested).expect("repaired nested shared"),
		b"exports.Shared = 1;\n"
	);

	assert_eq!(
		std::fs::read(&Hoisted).expect("hoisted shared kept"),
		b"exports.Shared = 3;\n"
	);

	F.Place(&Requirements, &[]);

	assert_eq!(F.Context.Stats().Hits, 1);
}

#[test]
fn ScopedConflictIsPlacedUnderTheExtensionAndCached() {
	let F = Fixture::New();

	let Requirements = vec![
		crate::Modules::Place::Requirement {
			Name:"scoped-lib".to_string(),

			Range:"^1.0.0".to_string(),

			Scope:Some("ext-a".to_string()),
		},
		crate::Modules::Place::Requirement {
			Name:"scoped-lib".to_string(),

			Range:"^2.0.0".to_string(),

			Scope:Some("ext-b".to_string()),
		},
	];

	let Destination = F.Destination();

	F.Place(&Requirements, &[]);

	let Hoisted = Destination.join("scoped-lib/index.js");

	let Scoped = F.Extensions().join("ext-a/node_modules/scoped-lib/index.js");

	let Unscoped =
		F.Extensions().join("ext-b/node_modules/scoped-lib/index.js");

	assert_eq!(
		std::fs::read(&Hoisted).expect("hoisted scoped-lib"),
		b"exports.Scoped = 2;\n",
		"the higher compatible version is hoisted"
	);

	assert_eq!(
		std::fs::read(&Scoped).expect("scoped scoped-lib"),
		b"exports.Scoped = 1;\n",
		"the conflicting extension gets its own compatible copy"
	);

	assert!(
		!Unscoped.exists(),
		"the extension satisfied by the hoisted version gets no duplicate copy"
	);

	assert_eq!(F.Context.Stats().Misses, 1);

	std::fs::remove_file(&Scoped).expect("remove scoped copy");

	F.Place(&Requirements, &[]);

	assert_eq!(F.Context.Stats().Repairs, 1);

	assert_eq!(
		std::fs::read(&Scoped).expect("repaired scoped copy"),
		b"exports.Scoped = 1;\n"
	);
}

#[test]
fn Requirements_Are_Derived_From_Rows_Runtime_And_Aliases_Once() {
	let Row = |Directory:&str, Dependencies:&[&str]| {
		Store::Interface::Extension::Type {
			Browser:None,
			Dependencies:Dependencies
				.iter()
				.map(|Each| (*Each).to_string())
				.collect(),
			Derivation:String::from("test"),
			Directory:Directory.to_string(),
			ID:format!("test.{Directory}"),
			Main:None,
			Name:Directory.to_string(),
			Publisher:String::from("test"),
			Version:String::from("0.0.0"),
		}
	};

	let Rows = vec![
		Row("ext-a", &["shared@^1.0.0", "@scope/lib@2.0.0"]),
		Row("skip-me", &["ignored@1.0.0"]),
	];

	let Excluded = vec![String::from("skip-me")];

	let Runtime = vec![(String::from("telemetry-dep"), String::from("3.4.8"))];

	let Shared = vec![
		(String::from("@typescript/typescript6"), String::from("typescript")),
		(String::from("alias-only"), String::from("placed-only")),
	];

	let (Requirements, Aliases) =
		Plan_Requirements(&Rows, &Excluded, &Runtime, &Shared, |Name| {
			matches!(Name, "@typescript/typescript6" | "placed-only")
		});

	assert!(Requirements.iter().any(|Each| {
		Each.Name == "shared"
			&& Each.Range == "^1.0.0"
			&& Each.Scope.as_deref() == Some("ext-a")
	}));

	assert!(Requirements.iter().any(|Each| {
		Each.Name == "@scope/lib"
			&& Each.Range == "2.0.0"
			&& Each.Scope.as_deref() == Some("ext-a")
	}));

	assert!(Requirements.iter().any(|Each| {
		Each.Name == "telemetry-dep"
			&& Each.Range == "3.4.8"
			&& Each.Scope.is_none()
	}));

	assert!(
		Requirements.iter().all(|Each| Each.Name != "ignored"),
		"an excluded extension's packages stay out of the closure"
	);

	assert!(Requirements.iter().any(|Each| {
		Each.Name == "@typescript/typescript6"
			&& Each.Range == "*"
			&& Each.Scope.is_none()
	}));

	assert!(Requirements.iter().any(|Each| {
		Each.Name == "placed-only" && Each.Range == "*" && Each.Scope.is_none()
	}));

	assert_eq!(
		Aliases,
		vec![(
			String::from("@typescript/typescript6"),
			String::from("typescript")
		)]
	);
}
