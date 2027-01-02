//! # Fact::Declaration::Channels::Initializer: a handler identifier's same-file initializer
//!
//! ## Contract
//!
//! - `From_Program(<Text>, <Program>, <Name>) -> Option<String>`: resolves a bare
//!   identifier handler (`encryptionChannel`) to its `const` or `let` initializer
//!   in the parsed OXC program, whitespace-normalised and capped at 160 chars.
//! - `Fn(<Text>, <Name>) -> Option<String>`: the standalone parse wrapper over the
//!   same OXC parse boundary; malformed text contributes `None`.
//! - Refuses an empty or non-identifier name, an identifier with no
//!   `const`/`let` initializer, and a parse with diagnostics, with `None`.
//! - A `const` declaration wins over a `let` declaration, and the first
//!   declaration of that kind in source order wins, preserving the former
//!   keyword-order scan.
//!
//! ## Limits
//!
//! - Same-file declarations only; no constant evaluation or import resolution.
//! - The initializer is the OXC declarator initializer span joined with single
//!   spaces; comments inside the span stay as source text.

/// Resolve a bare identifier handler to its same-file `const`/`let` initializer.
pub fn From_Program<'a>(
	Text: &str,

	Program: &Syntactic::TypeScript::Oxc::Ast::ast::Program<'a>,

	Name: &str,
) -> Option<String> {
	if !Is_Identifier(Name) {
		return None;
	}

	let mut Collector = Initializer_Collector { Name, Found: Vec::new() };

	Syntactic::TypeScript::Traverse::Fn(Program, &mut Collector);

	let mut Found = Collector.Found;

	Found.sort_by_key(|(Is_Const, Start, _)| (!*Is_Const, *Start));

	for (_, Start, End) in Found {
		let Some(Raw) = Text.get(Start..End) else {
			continue;
		};

		let Resolved = Raw.split_whitespace().collect::<Vec<_>>().join(" ");

		if !Resolved.is_empty() {
			return Some(Resolved.chars().take(160).collect());
		}
	}

	None
}

/// Resolve a bare identifier handler (`encryptionChannel`) to its `const` or
/// `let` initializer in the same file, whitespace-normalised and capped at
/// 160 chars.
pub fn Fn(Text: &str, Name: &str) -> Option<String> {
	if !Is_Identifier(Name) {
		return None;
	}

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Text,
		"channels/initializer.ts",
	);

	if !Parsed.diagnostics.is_empty() {
		return None;
	}

	From_Program(Text, &Parsed.program, Name)
}

fn Is_Identifier(Name: &str) -> bool {
	!Name.is_empty()
		&& Name
			.chars()
			.all(|Each| Each.is_ascii_alphanumeric() || Each == '_' || Each == '$')
}

struct Initializer_Collector<'name> {
	Name: &'name str,

	Found: Vec<(bool, usize, usize)>,
}

impl<'a> Visit<'a> for Initializer_Collector<'_> {
	fn visit_variable_declaration(&mut self, It: &VariableDeclaration<'a>) {
		let Is_Const = It.kind == VariableDeclarationKind::Const;

		if Is_Const || It.kind == VariableDeclarationKind::Let {
			for Declarator in &It.declarations {
				if let BindingPattern::BindingIdentifier(Ident) = &Declarator.id {
					if Ident.name.as_str() == self.Name {
						if let Some(Init) = &Declarator.init {
							let Span = Init.span();

							self.Found.push((
								Is_Const,
								Span.start as usize,
								Span.end as usize,
							));
						}
					}
				}
			}
		}

		walk::walk_variable_declaration(self, It);
	}
}

use Syntactic::TypeScript::{
	Oxc::{
		Ast::ast::{BindingPattern, Program, VariableDeclaration, VariableDeclarationKind},
		GetSpan,
	},
	Traverse::{Visit, walk},
};