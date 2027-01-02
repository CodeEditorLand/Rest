//! # Test::Constants::ExportedConstantsAreDerivedWithoutPointers: exported string constants are derived from any parsed upstream file; a non-exported constant feeds resolution but is not a row, and no pointer list gates the file

/// Exported string constants are derived from any parsed upstream file; a
/// non-exported constant feeds resolution but is not a row, and no pointer
/// list gates the file.
#[test]
pub fn Fn() {
	let Text = "const Hidden = 'hidden';\nexport const Shown = `${Hidden}/shown`;\nexport const Number = 3;\nexport const Plain = 'plain';\n";

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		Text,
		oxc_span::SourceType::ts(),
	);

	assert!(Parsed.diagnostics.is_empty(), "the fixture parses");

	let Rows = Constants::Fn(Text, &Parsed.program, "vs/example/constants.ts");

	let Shown = Rows
		.iter()
		.find(|Each| Each.Name == "Shown")
		.expect("Shown is reflected without a pointer list");

	assert_eq!(Shown.Value, "hidden/shown");

	assert_eq!(Shown.Family, "vs/example/constants.ts");

	assert_eq!(Shown.Origin, "vs/example/constants.ts#Shown");

	assert!(
		Rows.iter().any(|Each| Each.Name == "Plain" && Each.Value == "plain"),
		"Plain is reflected"
	);

	assert!(
		!Rows.iter().any(|Each| Each.Name == "Hidden"),
		"non-exported constant must not be a row"
	);

	assert!(
		!Rows.iter().any(|Each| Each.Name == "Number"),
		"non-string constant must not be a row"
	);
}

use LibraryRest::Fact::Upstream::Constants;
