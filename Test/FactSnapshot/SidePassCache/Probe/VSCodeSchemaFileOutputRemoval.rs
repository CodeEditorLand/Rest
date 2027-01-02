//! # Test::FactSnapshot::SidePassCache::Probe::VSCodeSchemaFileOutputRemoval: VSCode schema generated-file output digest
//!
//! ## Contract
//!
//! - `Fn`: VSCodeSchema output digest covers its generated files; deleting
//!   one file misses until the file is restored.

/// The VSCodeSchema output digest covers its generated files.
#[test]
pub fn Fn() {
	let Root =
		TestSupport::Scratch::Dir::Fn("rest-sidepass-cache", "vscode-schema");

	let Store = Root.join("Knowledge.redb");

	let Editor = Root.join("Dependency/Microsoft/Dependency/Editor");

	for Relative in [
		"src/vs/editor/common/services/languageFeatures.ts",
		"src/vs/workbench/api/common/extHost.api.impl.ts",
		"src/vs/workbench/api/common/extHost.protocol.ts",
		"src/vscode-dts/vscode.d.ts",
	] {
		let At = Editor.join(Relative);

		std::fs::create_dir_all(At.parent().expect("editor file parent"))
			.expect("create editor directory");

		std::fs::write(&At, Relative.as_bytes()).expect("write editor input");
	}

	let API_File = Root.join(SidePassCache::VSCode_API_Output);

	let Dts_File = Root.join(SidePassCache::VSCode_Dts_Output);

	for File in [&API_File, &Dts_File] {
		std::fs::create_dir_all(File.parent().expect("generated parent"))
			.expect("create generated directory");

		std::fs::write(File, b"generated").expect("write generated output");
	}

	// Create an empty store so the output snapshot exists.
	Store::Upstream::VSCodeDTS::Write(&Store, &[]).expect("create store");

	let Manager = Manager(&Root);

	let Kind = SidePassCache::Kind::VSCodeSchema;

	let Input = Kind.Input_Digest(&Root);

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,
			&Root,
			Kind,
			&Input,
			Some(&Snap),
			None
		));
	}

	{
		let Snap = Snapshot_Of(&Store);

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	std::fs::remove_file(&API_File).expect("delete generated API file");

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit(), "a missing generated file is a miss");

		assert_eq!(Miss.Why(), Why_Rebuilt::Output_Missing);
	}

	// Prune evicts the marker for a missing generated file; re-record heals.
	let Report = {
		let Snap = Snapshot_Of(&Store);

		SidePassCache::Prune(
			&Manager,
			&Root,
			&Inputs_With(&Root, Kind, Input.clone()),
			Some(&Snap),
		)
	};

	assert!(
		Report.Dead >= 1,
		"missing generated file evicts marker: {Report:?}"
	);

	{
		let Snap = Snapshot_Of(&Store);

		let Miss =
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap));

		assert!(!Miss.Is_Hit());

		assert_eq!(Miss.Why(), Why_Rebuilt::Cold);
	}

	std::fs::write(&API_File, b"generated")
		.expect("restore generated API file");

	{
		let Snap = Snapshot_Of(&Store);

		assert!(SidePassCache::Record(
			&Manager,
			&Root,
			Kind,
			&Input,
			Some(&Snap),
			None
		));

		assert!(
			SidePassCache::Probe(&Manager, &Root, Kind, &Input, Some(&Snap))
				.Is_Hit()
		);
	}

	let _ = std::fs::remove_dir_all(&Root);
}

use Hosted::Stage::Why_Rebuilt;
use LibraryRest::CLI::Run::Inspect::Fact::SidePassCache;

use crate::SidePassCache::Support::{
	Cache::Manager::Fn as Manager,
	Cache::SnapshotOf::Fn as Snapshot_Of,
	Input::InputsWith::Fn as Inputs_With,
};
