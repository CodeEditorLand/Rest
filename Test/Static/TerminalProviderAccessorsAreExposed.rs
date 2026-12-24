use LibraryRest::Fact::Analysis::Kinds;
use LibraryRest::Fact::Analysis::Match;

use oxc_allocator::Allocator;

use oxc_span::SourceType;

/// The accessor exposes every terminal provider callback registry.
#[test]
pub fn Fn() {
	let Accessor = include_str!(
		"../../Configuration/Source/Rewrite/Program/Payload/CELExposeAccessor.ts"
	);

	for Name in [
		"TerminalLinkProvider",
		"TerminalLinkProviderService",
		"TerminalCompletion",
		"TerminalCompletionService",
		"TerminalQuickFix",
		"TerminalQuickFixService",
		"TerminalProfile",
		"TerminalProfileService",
	] {
		assert!(
			Accessor.contains(&format!("{Name}: Resolve(")),
			"the accessor exposes {Name}"
		);
	}

	for Service in [
		"ITerminalLinkProviderService",
		"ITerminalCompletionService",
		"ITerminalQuickFixService",
		"ITerminalProfileService",
	] {
		assert!(Accessor.contains(Service), "the accessor imports {Service}");
	}
}
