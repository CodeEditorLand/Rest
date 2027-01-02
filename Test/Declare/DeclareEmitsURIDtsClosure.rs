//! # Test::Declare::DeclareEmitsURIDtsClosure: `tsrs` emits the `uri.d.ts` closure beside the compiled module

/// `tsrs` emits the `uri.d.ts` closure beside the compiled module.
#[test]
pub fn Fn() {
	let Root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	let Source = Root.join("../../Dependency/Microsoft/Dependency/Editor/src");

	assert!(
		Source.join("vs/base/common/uri.ts").is_file(),
		"the pinned Editor source has vs/base/common/uri.ts"
	);

	let Out = Scratch::Dir::Fn("rest-declare", "closure");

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

	Scratch::Clean::Fn(&Out);
}

use std::path::PathBuf;

use TestSupport::Scratch;
