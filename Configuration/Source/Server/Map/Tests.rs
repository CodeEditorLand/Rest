use super::Fn;

fn Fixture(Name:&str) -> tempfile::TempDir {
	let Directory = tempfile::tempdir().expect("temp dir");

	let Root = Directory.path().join(Name);

	std::fs::create_dir_all(&Root).expect("fixture root");

	Directory
}

/// The existing sibling behaviour is unchanged: `<module>.map` is removed and
/// the trailing comment stripped, returning one removed map.
#[test]
fn sibling_map_is_removed_as_before() {
	let Directory = Fixture("sibling");

	let Module = Directory.path().join("module.js");

	std::fs::write(
		&Module,
		"export const A = 1;\n//# sourceMappingURL=module.js.map\n",
	)
	.expect("module");

	std::fs::write(Directory.path().join("module.js.map"), "{\"version\":3}")
		.expect("map");

	let Removed = Fn(&[Module.clone()]).expect("maps dropped");

	assert_eq!(Removed, 1);

	assert!(!Directory.path().join("module.js.map").exists());

	let Text = std::fs::read_to_string(&Module).expect("module");

	assert!(!Text.contains("sourceMappingURL"));

	assert!(Text.contains("export const A = 1;"));
}

/// A map referenced by another relative name (including a subdirectory) is
/// removed with the comment.
#[test]
fn differently_named_nested_map_is_removed() {
	let Directory = Fixture("named");

	let Out = Directory.path().join("out");

	std::fs::create_dir_all(Out.join("maps")).expect("maps dir");

	let Module = Out.join("module.js");

	std::fs::write(&Module, "code();\n//# sourceMappingURL=maps/custom.map\n")
		.expect("module");

	let Map = Out.join("maps").join("custom.map");

	std::fs::write(&Map, "{\"version\":3}").expect("map");

	let Removed = Fn(&[Module.clone()]).expect("maps dropped");

	assert_eq!(Removed, 1);

	assert!(!Map.exists());

	assert!(
		!std::fs::read_to_string(&Module)
			.expect("module")
			.contains("sourceMappingURL")
	);
}

/// A block-comment reference with a cache-busting query names the local map.
#[test]
fn block_comment_with_query_removes_named_map() {
	let Directory = Fixture("query");

	let Module = Directory.path().join("module.js");

	std::fs::write(&Module, "code();\n/*# sourceMappingURL=other.map?v=2 */\n")
		.expect("module");

	let Map = Directory.path().join("other.map");

	std::fs::write(&Map, "{\"version\":3}").expect("map");

	let Removed = Fn(&[Module.clone()]).expect("maps dropped");

	assert_eq!(Removed, 1);

	assert!(!Map.exists());

	assert!(
		!std::fs::read_to_string(&Module)
			.expect("module")
			.contains("sourceMappingURL")
	);
}

/// A referenced map that is already absent is the normal off state: only the
/// dangling comment is stripped and nothing is counted.
#[test]
fn missing_referenced_map_only_strips_comment() {
	let Directory = Fixture("missing");

	let Module = Directory.path().join("module.js");

	std::fs::write(&Module, "code();\n//# sourceMappingURL=gone.map\n")
		.expect("module");

	let Removed = Fn(&[Module.clone()]).expect("maps dropped");

	assert_eq!(Removed, 0);

	let Text = std::fs::read_to_string(&Module).expect("module");

	assert_eq!(Text, "code();\n");
}

/// A URL with a scheme is not a local map: the comment stays and the named
/// local file is not touched.
#[test]
fn external_reference_keeps_comment() {
	let Directory = Fixture("external");

	let Module = Directory.path().join("module.js");

	std::fs::write(
		&Module,
		"code();\n//# sourceMappingURL=https://cdn.example/x.map\n",
	)
	.expect("module");

	let Removed = Fn(&[Module.clone()]).expect("maps dropped");

	assert_eq!(Removed, 0);

	assert!(
		std::fs::read_to_string(&Module)
			.expect("module")
			.contains("https://cdn.example/x.map")
	);
}

/// A `../` reference that climbs out of the module's directory is refused:
/// the outside file is never removed and the comment stays.
#[test]
fn escaping_reference_is_not_followed() {
	let Directory = Fixture("escape");

	let Out = Directory.path().join("out");

	std::fs::create_dir_all(&Out).expect("out");

	let Module = Out.join("module.js");

	std::fs::write(&Module, "code();\n//# sourceMappingURL=../outside.map\n")
		.expect("module");

	let Outside = Directory.path().join("outside.map");

	std::fs::write(&Outside, "{\"version\":3}").expect("outside map");

	let Removed = Fn(&[Module.clone()]).expect("maps dropped");

	assert_eq!(Removed, 0);

	assert!(Outside.exists());

	assert!(
		std::fs::read_to_string(&Module)
			.expect("module")
			.contains("../outside.map")
	);
}

/// A local reference to something that is not a `.map` file is not removed.
#[test]
fn non_map_reference_is_not_followed() {
	let Directory = Fixture("nonmap");

	let Module = Directory.path().join("module.js");

	std::fs::write(&Module, "code();\n//# sourceMappingURL=notes.txt\n")
		.expect("module");

	let Notes = Directory.path().join("notes.txt");

	std::fs::write(&Notes, "keep me").expect("notes");

	let Removed = Fn(&[Module.clone()]).expect("maps dropped");

	assert_eq!(Removed, 0);

	assert!(Notes.exists());

	assert!(
		std::fs::read_to_string(&Module).expect("module").contains("notes.txt")
	);
}

/// The sibling map is still removed when the comment names another local map,
/// and both removals are counted.
#[test]
fn sibling_and_referenced_map_are_both_removed() {
	let Directory = Fixture("both");

	let Module = Directory.path().join("module.js");

	std::fs::write(&Module, "code();\n//# sourceMappingURL=renamed.map\n")
		.expect("module");

	let Sibling = Directory.path().join("module.js.map");

	let Renamed = Directory.path().join("renamed.map");

	std::fs::write(&Sibling, "{\"version\":3}").expect("sibling");

	std::fs::write(&Renamed, "{\"version\":3}").expect("renamed");

	let Removed = Fn(&[Module.clone()]).expect("maps dropped");

	assert_eq!(Removed, 2);

	assert!(!Sibling.exists());

	assert!(!Renamed.exists());

	assert!(
		!std::fs::read_to_string(&Module)
			.expect("module")
			.contains("sourceMappingURL")
	);
}

/// A module without a trailing comment is left byte-for-byte unchanged even
/// when its sibling map is removed.
#[test]
fn module_without_comment_is_untouched() {
	let Directory = Fixture("nocomment");

	let Module = Directory.path().join("module.js");

	std::fs::write(&Module, "code();\n").expect("module");

	let Sibling = Directory.path().join("module.js.map");

	std::fs::write(&Sibling, "{\"version\":3}").expect("sibling");

	let Removed = Fn(&[Module.clone()]).expect("maps dropped");

	assert_eq!(Removed, 1);

	assert!(!Sibling.exists());

	assert_eq!(std::fs::read_to_string(&Module).expect("module"), "code();\n");
}
