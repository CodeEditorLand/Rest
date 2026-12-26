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

	/// Own the process working directory for one fixture's placement calls.
	fn Enter(&self) -> WorkingDirectory {
		let Lock = CWD.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner());

		let Previous = std::env::current_dir().expect("cwd");

		std::env::set_current_dir(&self.Work).expect("cwd switches to fixture");

		WorkingDirectory { Previous, _Lock:Lock }
	}

	/// Run the cached placement against this fixture's explicit context.
	fn Place(&self, Names:&[String], Aliases:&[(String, String)]) {
		let _Guard = self.Enter();

		super::Place(Names, &self.Destination(), Aliases, Some(&self.Context))
			.expect("placement");
	}
}

#[test]
fn Miss_Then_Hit_Then_Source_Change_Miss() {
	let F = Fixture::New();

	let Names = vec!["pkg-a".to_string()];

	let Destination = F.Destination();

	F.Place(&Names, &[]);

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

	F.Place(&Names, &[]);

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

	F.Place(&Names, &[]);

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

	let Names = vec!["pkg-a".to_string()];

	let Destination = F.Destination();

	F.Place(&Names, &[]);

	let Index = Destination.join("pkg-a/index.js");

	let Original = std::fs::read(&Index).expect("original index");

	std::fs::remove_file(&Index).expect("remove index");

	F.Place(&Names, &[]);

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 1);

	assert_eq!(Stats.Repairs, 1);

	assert_eq!(Stats.Hits, 0);

	assert_eq!(std::fs::read(&Index).expect("restored index"), Original);

	// Same length, different bytes: the content digest still detects it.
	let Altered = b"module.exports = require('pkg-a');\n";

	assert_eq!(Altered.len(), Original.len());

	std::fs::write(&Index, Altered).expect("alter index");

	F.Place(&Names, &[]);

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 1);

	assert_eq!(Stats.Repairs, 2);

	assert_eq!(Stats.Hits, 0);

	assert_eq!(std::fs::read(&Index).expect("repaired index"), Original);

	F.Place(&Names, &[]);

	assert_eq!(F.Context.Stats().Hits, 1);
}

#[test]
fn AliasIsHonouredAndPartOfTheKey() {
	let F = Fixture::New();

	let Names = vec!["pkg-a".to_string()];

	let Aliases = vec![("pkg-b".to_string(), "shared-b".to_string())];

	let Destination = F.Destination();

	F.Place(&Names, &Aliases);

	assert!(Destination.join("shared-b/dist/b.js").is_file());

	assert!(
		!Destination.join("pkg-b").exists(),
		"the alias replaces the package name in the destination"
	);

	assert_eq!(F.Context.Stats().Misses, 1);

	F.Place(&Names, &Aliases);

	assert_eq!(F.Context.Stats().Hits, 1);

	// A different alias set is a different key and places again.
	let Other = vec![("pkg-b".to_string(), "other-b".to_string())];

	F.Place(&Names, &Other);

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 2);

	assert_eq!(Stats.Hits, 1);

	assert!(Destination.join("other-b/dist/b.js").is_file());
}

#[test]
fn MissingRequiredDependencyStaysOnUncachedPath() {
	let F = Fixture::New();

	let Names = vec!["absent-pkg".to_string()];

	F.Place(&Names, &[]);

	F.Place(&Names, &[]);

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

	let Names = vec!["pkg-a".to_string()];

	let Destination = F.Destination();

	F.Place(&Names, &[]);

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

	F.Place(&Names, &[]);

	let Stats = F.Context.Stats();

	assert_eq!(Stats.Misses, 1);

	assert_eq!(Stats.Repairs, 1);

	assert_eq!(Stats.Hits, 0);

	assert_eq!(std::fs::read(&Index).expect("replaced index"), Original);

	F.Place(&Names, &[]);

	assert_eq!(F.Context.Stats().Hits, 1);
}

#[test]
fn NewTargetRestoresPlacedTreeWithoutPlacing() {
	let F = Fixture::New();

	let Names = vec!["pkg-a".to_string()];

	F.Place(&Names, &[]);

	assert_eq!(F.Context.Stats().Misses, 1);

	// Same cache and sources, a fresh staging target: the key is relative to
	// the target, so the verified tree object restores every placed file.
	let Target_B = F.Root.join("target-b");

	std::fs::create_dir_all(&Target_B).expect("target-b");

	let Context_B = Rest_Cache::Context::Explicit(&F.Cache, &Target_B);

	let Destination_B = Target_B.join("extensions").join("node_modules");

	{
		let _Guard = F.Enter();

		super::Place(&Names, &Destination_B, &[], Some(&Context_B))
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

	let Names = vec!["pkg-a".to_string()];

	let Destination = F.Destination();

	F.Place(&Names, &[]);

	let Stray = Destination.join("pkg-a/stray.txt");

	std::fs::write(&Stray, b"stray").expect("stray");

	let Stale = Destination.join("stale-package/package.json");

	Write(&Stale, "{}");

	// Extras are not expected outputs: the verified placed files still hit.
	F.Place(&Names, &[]);

	assert_eq!(F.Context.Stats().Hits, 1);

	assert_eq!(std::fs::read(&Stray).expect("stray kept"), b"stray");

	assert!(Stale.is_file());

	// A repair restores only the expected file and leaves the extras alone.
	let Index = Destination.join("pkg-a/index.js");

	let Original = std::fs::read(&Index).expect("original index");

	std::fs::remove_file(&Index).expect("remove index");

	std::fs::write(&Stray, b"changed stray").expect("alter stray");

	F.Place(&Names, &[]);

	assert_eq!(std::fs::read(&Index).expect("restored index"), Original);

	assert_eq!(std::fs::read(&Stray).expect("stray kept"), b"changed stray");

	assert_eq!(F.Context.Stats().Repairs, 1);
}

#[test]
fn DefaultPathWithoutContextPlacesAndRecordsNothing() {
	let F = Fixture::New();

	let Names = vec!["pkg-a".to_string()];

	let Destination = F.Destination();

	{
		let _Guard = F.Enter();

		super::Place(&Names, &Destination, &[], None)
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
