//! # Rewrite::Pass::Static::Tests::static_alias_skipped_and_absent_are_unchanged: a skip and an absent server module both leave the report empty

/// A skip and an absent server module both leave the report empty.
#[test]
fn static_alias_skipped_and_absent_are_unchanged() {
	let Dir = std::env::temp_dir()
		.join(format!("rest-static-alias-absent-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Dir);

	assert_eq!(Files(&Dir, false), Default::default());

	std::fs::create_dir_all(Dir.join("vs/server/node")).unwrap();

	let Path = Dir.join("vs/server/node/webClientServer.js");

	std::fs::write(&Path, "export const STATIC_PATH = `/static`;\n").unwrap();

	assert_eq!(Files(&Dir, true), Default::default());

	assert_eq!(
		std::fs::read_to_string(&Path).unwrap(),
		"export const STATIC_PATH = `/static`;\n",
		"a skipped pass does not touch the module"
	);

	let Anchorless = Files(&Dir, false);

	assert_eq!(Anchorless.Written.len(), 0);

	assert_eq!(Anchorless.Unchanged, 1);

	let _ = std::fs::remove_dir_all(&Dir);
}

use crate::Rewrite::Pass::Static::Files::Fn as Files;
