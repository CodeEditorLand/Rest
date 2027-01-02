//! # Test::Fact::Events::EventsNestedTypeLiteralIsNotAttributedToEnclosingService: the events collector reads only direct interface/class members: a nested object type literal in a parameter is not attributed to the enclosing class

/// The events collector reads only direct interface/class members: a nested
/// object type literal in a constructor/options parameter is not attributed to
/// the enclosing class (Prime-assist events oracle, the 30 facts-only rows).
#[test]
pub fn Fn() {
	let Root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
		.join("../../Dependency/Microsoft/Dependency/Editor/src");

	let Path = Root
		.join("vs/platform/extensionManagement/common/extensionTipsService.ts");

	let Text =
		std::fs::read_to_string(&Path).expect("extensionTipsService.ts reads");

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		&Text,
		oxc_span::SourceType::ts(),
	);

	assert!(Parsed.diagnostics.is_empty(), "the pinned module parses");

	assert!(
		!LibraryRest::Fact::Member::Events::From::Fn(&Text, &Parsed.program)
			.iter()
			.any(|Each| {
				Each.Service == "AbstractNativeExtensionTipsService"
					&& (Each.Name == "onDidOpenMainWindow"
						|| Each.Name == "onDidFocusMainWindow")
			}),
		"a nested type literal is not attributed to the enclosing class"
	);
}
