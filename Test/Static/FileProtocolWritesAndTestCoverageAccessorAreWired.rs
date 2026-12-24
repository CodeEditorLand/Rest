/// The Rest polyfill writes `vscode-file://` PUT/POST bodies through
/// `Channel.FileWrite`, and the accessor exposes coverage application to Sky.
#[test]
pub fn Fn() {
	let FileProtocol = include_str!(
		"../../Configuration/Source/Rewrite/Polyfill/FileProtocol.ts"
	);

	assert!(FileProtocol.contains("\"PUT\" || method === \"POST\""));

	assert!(FileProtocol.contains("Channel.FileWrite"));

	let Accessor = include_str!(
		"../../Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts"
	);

	assert!(Accessor.contains("TestCoverage"));

	assert!(Accessor.contains("ApplyTestCoverage"));
}

use LibraryRest::Fact::Analysis::Kinds;
use LibraryRest::Fact::Analysis::Match;

use oxc_allocator::Allocator;

use oxc_span::SourceType;
