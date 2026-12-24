use LibraryRest::Build;
use LibraryRest::Bundle;
use LibraryRest::Compiler;
use LibraryRest::Configuration;
use LibraryRest::Mangle;
use LibraryRest::NLS;
use LibraryRest::Worker;

/// `NLS::Extract::Read::Fn` reads the `{ key, comment }` object form the compiler
/// emits for both `localize` and `localize2`.
#[test]
pub fn Fn() {
	let Entries = NLS::Extract::Read::Fn::Fn(
		r#"
const A = nls.localize({ key: 'obj.key', comment: ['note'] }, 'Object Default');
const B = localize2({ key: 'obj.two' }, 'Two Default');
"#,
	);

	assert_eq!(
		Entries.get("obj.key").map(String::as_str),
		Some("Object Default")
	);

	assert_eq!(Entries.get("obj.two").map(String::as_str), Some("Two Default"));
}
