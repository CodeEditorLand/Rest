//! # Reach::Specifiers: every module specifier in one file

/// Every module specifier in one file, collected by walking the OXC AST.
///
/// A visitor rather than a top-level statement scan: dynamic `import()` is an
/// expression and can sit anywhere (inside a function, a conditional, an
/// object literal), so only a real walk sees all of them. Reading the source
/// text for `import(` would also match the same characters inside a string or
/// a comment. Also records the first string argument of `require` and
/// `importAMDNodeModule` calls, which name packages placed beside the tree.
pub(crate) fn Fn(Text:&str, File:&Path) -> Vec<String> {

	let Allocator = Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,

		Text,

		&File.to_string_lossy(),
	);

	let mut Collector = Collector { Out:Vec::new() };

	Collector.visit_program(&Parsed.program);

	Collector.Out
}

use std::path::Path;

use oxc_allocator::Allocator;

use oxc_ast_visit::Visit;

use crate::Reach::Support::Collector::Struct as Collector;
