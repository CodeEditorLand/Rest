/// `tsrs` emits the `uri.d.ts` closure beside the compiled module.
#[test]
pub fn Fn() {

	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Source = Root.join("../../Dependency/Microsoft/Dependency/Editor/src");

	assert!(
		Source.join("vs/base/common/uri.ts").is_file(),

		"the pinned Editor source has vs/base/common/uri.ts"
	);

	let Out = std::env::temp_dir()
		.join(format!("rest-declare-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Out);

	assert!(
		LibraryRest::Declare::Fn::Fn(&Out, &Source).expect("declares") >= 1,

		"at least one declaration file is emitted"
	);

	let URI = Out.join("vs/base/common/uri.d.ts");

	assert!(URI.is_file(), "uri.d.ts is emitted under <Out>/vs/base/common");

	assert!(
		std::fs::read_to_string(&URI)
			.expect("uri.d.ts reads")
			.contains("export declare class URI"),

		"uri.d.ts declares the URI class"
	);

	let _ = std::fs::remove_dir_all(&Out);
}

use std::path::PathBuf;
