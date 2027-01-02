//! # Rest::Test::FactSnapshot::VSCodeProcessModel: source-derived process-model side pass
//!
//! ## Contract
//! - `Process_Model_Derives_From_Scanned_Entry_Points_And_Runtime_Descriptors`:
//!   scanned upstream `entryPoint` declarations, bootstrap imports and Land
//!   runtime descriptor call sites derive rows; a file that merely exists at a
//!   layout path (no declared entry point or descriptor) derives no row, and a
//!   declared entry point whose upstream target source is missing derives no
//!   row.
//! - `Process_Model_Digest_Tracks_Scanned_Inputs_And_Publishes`: a new runtime
//!   descriptor source changes `Input_Digest`, `Publish` writes the derived
//!   rows through `Store::Upstream::VSCodeProcessModel` into a temporary store
//!   and reads the same row count back.
//! - `MUST` use temporary directories only; no repository store or cache is
//!   touched.

fn Write_File(Path: &Path, Text: &str) {
	std::fs::create_dir_all(Path.parent().expect("file parent"))
		.expect("create parent");

	std::fs::write(Path, Text).expect("write file");
}

fn Seed_Upstream(Root: &Path) -> PathBuf {
	let Editor = Root.join("Dependency/Microsoft/Dependency/Editor");

	Write_File(
		&Editor.join(
			"src/vs/platform/terminal/electron-main/electronPtyHostStarter.ts",
		),
		"export const Starter = { entryPoint: 'vs/platform/terminal/node/ptyHostMain' };\n",
	);

	Write_File(
		&Editor.join("src/vs/platform/terminal/node/ptyHostMain.ts"),
		"export function main() {}\n",
	);

	Write_File(
		&Editor.join(
			"src/vs/platform/sharedProcess/electron-main/sharedProcess.ts",
		),
		"export const Host = { entryPoint: 'vs/code/electron-utility/sharedProcess/sharedProcessMain' };\n",
	);

	Write_File(
		&Editor.join("src/vs/platform/sharedProcess/node/sharedProcess.ts"),
		"export interface ISharedProcessConfiguration { readonly machineId: string; }\n",
	);

	Write_File(
		&Editor.join("src/server-main.ts"),
		"export const Start = () => import('./vs/server/node/server.main.js');\n",
	);

	Write_File(
		&Editor.join("src/vs/server/node/server.main.ts"),
		"export function start() {}\n",
	);

	Write_File(
		&Root.join("Element/Mountain/Configuration/Source/ProcessManagement/CocoonManagement/Launch/LaunchAndManageCocoonSideCar.rs"),

		"let Specification = Hosted::Platform::Process::Supervisor::Child_Specification::ChildSpecification::New(\"cocoon\", Command);\n",
	);

	Write_File(
		&Root.join(
			"Element/Rest/Configuration/Source/Fact/Upstream/Identity.rs",
		),
		"let Specification = Hosted::Process::Specification::Specification::New(\"git\").With_Arguments([\"rev-parse\", \"HEAD\"]);\n",
	);

	Editor
}

#[test]
fn Process_Model_Derives_From_Scanned_Entry_Points_And_Runtime_Descriptors() {
	let Root =
		TestSupport::Scratch::Dir::Fn("land-rest-process-model-test", "derive");

	let _Editor = Seed_Upstream(&Root);

	let Rows = LibraryRest::Fact::Upstream::VSCodeProcessModel::Fn(&Root)
		.expect("derive rows");

	let Find =
		|Name: &str| Rows.iter().find(|Row| Row.Process == Name).expect(Name);

	let Pty = Find("VSCodePtyHost");

	assert_eq!(Pty.Role, "utility");

	assert_eq!(Pty.Kind, "Utility");

	assert_eq!(Pty.Entry, "src/vs/platform/terminal/node/ptyHostMain.ts");

	assert!(Pty.Source.starts_with("upstream-entrypoint:"), "{}", Pty.Source);

	let Server = Find("VSCodeServer");

	assert_eq!(Server.Kind, "Shared");

	assert_eq!(Server.Role, "shared");

	let Cocoon = Find("Cocoon");

	assert_eq!(Cocoon.Role, "extension-host");

	assert_eq!(Cocoon.Kind, "ExtensionHost");

	assert_eq!(Cocoon.Owner, "Rust");

	assert_eq!(Cocoon.Host, "Mountain");

	assert!(
		Cocoon.Source.starts_with("runtime-child-specification:cocoon@"),
		"{}",
		Cocoon.Source
	);

	let Git = Find("Git");

	assert_eq!(Git.Role, "external");

	assert_eq!(Git.Owner, "External");

	assert_eq!(Git.Host, "Rest");

	assert!(
		!Rows.iter().any(|Row| Row.Process == "VSCodeSharedProcess"),
		"a declared entry point with a missing upstream target derives no row"
	);

	assert!(
		!Rows.iter().any(|Row| Row.Process.contains("ISharedProcess")),
		"a layout file without a descriptor derives no row"
	);

	assert!(
		Rows.iter().enumerate().all(|(Index, Row)| Row.Index as usize == Index),
		"row indices are sequential"
	);
}

#[test]
fn Process_Model_Digest_Tracks_Scanned_Inputs_And_Publishes() {
	let Root =
		TestSupport::Scratch::Dir::Fn("land-rest-process-model-test", "digest");

	let _Editor = Seed_Upstream(&Root);

	let Before =
		LibraryRest::Fact::Upstream::VSCodeProcessModel::Input_Digest(&Root);

	Write_File(
		&Root.join("Element/Mountain/Configuration/Source/ProcessManagement/GroveManagement/Launch/LaunchAndManageGroveSideCar/Fn.rs"),

		"let Specification = Hosted::Platform::Process::Supervisor::Child_Specification::ChildSpecification::New(\"grove\", Command);\n",
	);

	let After =
		LibraryRest::Fact::Upstream::VSCodeProcessModel::Input_Digest(&Root);

	assert_ne!(
		Before, After,
		"a new runtime descriptor source changes the side-pass digest"
	);

	let Store = Root.join("Knowledge.redb");

	let Count =
		LibraryRest::Fact::Upstream::VSCodeProcessModel::Publish(&Store, &Root)
			.expect("publish rows");

	assert_eq!(
		Count,
		LibraryRest::Fact::Upstream::VSCodeProcessModel::Fn(&Root)
			.expect("derive rows")
			.len()
	);

	let Read =
		Store::Upstream::VSCodeProcessModel::Read(&Store).expect("read rows");

	assert_eq!(Read.len(), Count);

	assert!(Read.iter().any(|Row| Row.Process == "Grove"));
}

use std::path::{Path, PathBuf};
