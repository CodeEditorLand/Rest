//! # Mangle: short names for class-private members (`#name`)
//!
//! ## Contract
//!
//! - `Fn(<Text>) -> Result<Option<String>, Vec<String>>`: renames every
//!   distinct `#private` class member name in one emitted JavaScript module to
//!   a short name (`#a`, `#b`, ...), consistently across declarations, reads,
//!   writes, `in` checks and accessors; `Ok(None)` when the module declares no
//!   `#private` name.
//! - `MUST` map distinct original names to distinct short names in the same
//!   module (mechanism: one `HashMap<String, String>` filled once per module
//!   and applied to every span).
//! - `MUST` apply all edits through `Patch::Fn`, so a drifted span refuses the
//!   whole rename instead of half-applying it (mechanism: `Patch::Edit` with
//!   `Expected`).
//! - `MUST` skip a candidate short name that is a reserved word (mechanism:
//!   `Reserved` check in `Short`).
//! - Refuses parse diagnostics and patch refusals as `Err`, never a half edit
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Renames `#private` names only; TypeScript `private` members (erased by the
//!   transformer before this pass) and ordinary `_`-prefixed properties are not
//!   renamed yet.
//! - Source maps are not rewritten for the renamed spans; a mangled module's
//!   map points at the pre-mangle column offsets.
//! - A mangled name's scope is the module text: the same original name in two
//!   classes of one module gets one short name (still distinct private scopes,
//!   so semantics hold).
//!
//! Because: emitted modules carry `#private` implementation names that no
//! consumer can see, and a release build should not ship them in readable
//! form; a span-verified AST pass is the one place that can rename them
//! without guessing at text.

use std::collections::HashMap;

use oxc_allocator::Allocator;
use oxc_ast::ast::PrivateIdentifier;
use oxc_ast_visit::{Visit, walk};
use oxc_parser::Parser;
use oxc_span::SourceType;

use crate::Patch;

/// Names a short identifier must not take (JavaScript reserved words and
/// strict-mode reserved words that are also valid `IdentifierName`s).
const Reserved:&[&str] = &[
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

/// Collect every distinct `#private` name in declaration order.
struct Collector<'a> {
	Names:Vec<String>,

	_Mark:std::marker::PhantomData<&'a ()>,
}

impl<'a> Visit<'a> for Collector<'a> {
	fn visit_private_identifier(&mut self, It:&PrivateIdentifier<'a>) {
		let Name = It.name.as_str().to_string();

		if !self.Names.contains(&Name) {
			self.Names.push(Name);
		}

		walk::walk_private_identifier(self, It);
	}
}

/// One candidate short name for the index `N`: `a`..`z`, `A`..`Z`, then
/// `a0`..`a9`, `aa`.. skipping reserved words.
fn Short(mut N:usize) -> String {
	const Letters:&[u8] =
		b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ";

	loop {
		let Base = Letters.len();

		let mut Name = String::new();

		let mut Left = N;

		loop {
			Name.insert(0, Letters[Left % Base] as char);

			Left /= Base;

			if Left == 0 {
				break;
			}

			Left -= 1;
		}

		if !Reserved.contains(&Name.as_str()) {
			return Name;
		}

		N += 1;
	}
}

/// Rename every distinct `#private` name in one emitted module.
///
/// Returns `None` when the module has no `#private` name.
///
/// # Errors
///
/// Returns the parser diagnostics when the text does not parse, and the patch
/// refusal when a rename span does not land on the bytes it was read from.
pub fn Fn(Text:&str) -> Result<Option<String>, Vec<String>> {
	// Fast path: a module without `#` cannot declare a private member.
	if !Text.contains('#') {
		return Ok(None);
	}

	let Allocator = Allocator::default();

	let Return = Parser::new(&Allocator, Text, SourceType::mjs()).parse();

	let Errors:Vec<String> =
		Return.diagnostics.iter().map(|Each| Each.to_string()).collect();

	if !Errors.is_empty() {
		return Err(Errors);
	}

	let mut Collect =
		Collector { Names:Vec::new(), _Mark:std::marker::PhantomData };

	Collect.visit_program(&Return.program);

	if Collect.Names.is_empty() {
		return Ok(None);
	}

	let mut Map:HashMap<String, String> = HashMap::new();

	for (Index, Name) in Collect.Names.iter().enumerate() {
		Map.insert(Name.clone(), Short(Index));
	}

	let mut Edits:Vec<Patch::Edit> = Vec::new();

	struct Renamer<'a, 'm> {
		Text:&'a str,

		Map:&'m HashMap<String, String>,

		Edits:Vec<Patch::Edit>,
	}

	impl<'a> Visit<'a> for Renamer<'a, '_> {
		fn visit_private_identifier(&mut self, It:&PrivateIdentifier<'a>) {
			let Original = It.name.as_str();

			if let Some(Short_Name) = self.Map.get(Original) {
				let Start = It.span.start as usize;

				let End = It.span.end as usize;

				if let Some(Expected) = self.Text.get(Start..End) {
					self.Edits.push(Patch::Edit {
						Start,

						End,

						Expected:Expected.to_string(),

						Replacement:format!("#{Short_Name}"),
					});
				}
			}

			walk::walk_private_identifier(self, It);
		}
	}

	let mut Rename = Renamer { Text, Map:&Map, Edits:Vec::new() };

	Rename.visit_program(&Return.program);

	// `Renamer` borrows the program from `Allocator`; collect the edits and
	// drop the AST before the patch runs.
	let Edits = Rename.Edits;

	match crate::Patch::Fn(Text, &Edits) {
		Ok(Next) => Ok(Some(Next)),

		Err(Why) => Err(vec![format!("mangle patch refused: {Why:?}")]),
	}
}
