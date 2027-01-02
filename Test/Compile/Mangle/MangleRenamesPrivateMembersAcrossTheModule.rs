//! # Test::Compile::Mangle::MangleRenamesPrivateMembersAcrossTheModule: the AST-based `#private` rename renames declarations and reads but not a same-spelled string literal

/// The AST-based `#private` rename renames declarations and reads but not a
/// same-spelled string literal.
#[test]
pub fn Fn() {
	let Out = Mangle::Fn::Fn(concat!(
		"class A { #secret = 1; read() { return this.#secret; } }\n",
		"const S = \"#secret\";\n",
	))
	.expect("the module parses")
	.expect("the module has a private member");

	assert!(Out.contains("#a = 1"), "declaration not renamed: {Out}");

	assert!(Out.contains("this.#a"), "read not renamed: {Out}");

	assert!(
		Out.contains("\"#secret\""),
		"the string literal was renamed: {Out}"
	);

	assert_eq!(
		Mangle::Fn::Fn("const A = 1;\n").expect("the module parses"),
		None
	);
}

use LibraryRest::{
	Build,
	Bundle,
	Compiler,
	Configuration,
	Mangle,
	NLS,
	Worker,
};
