//! # Mangle::Reserved: names a short identifier must not take

/// Names a short identifier must not take (JavaScript reserved words and
/// strict-mode reserved words that are also valid `IdentifierName`s).
pub(super) const Const:&[&str] = &[
	"await",

	"break",

	"case",

	"catch",

	"class",

	"const",

	"continue",

	"debugger",

	"default",

	"delete",

	"do",

	"else",

	"enum",

	"export",

	"extends",

	"false",

	"finally",

	"for",

	"function",

	"if",

	"import",

	"in",

	"instanceof",

	"new",

	"null",

	"return",

	"super",

	"switch",

	"this",

	"throw",

	"true",

	"try",

	"typeof",

	"var",

	"void",

	"while",

	"with",

	"yield",
];
