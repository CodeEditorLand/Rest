//! # StaticBlock::Shadowed: the names the block itself declares

/// The names the block itself declares.
///
/// A binding declared in the block shadows the class name for the whole block,
/// so a reference spelled like the class is not the class. This is a lexical
/// check, not resolved identity: it covers the block's own statement list, and
/// a name introduced by a destructuring pattern or a `catch` parameter is not
/// yet seen. `Fn` does not consult it: references are matched by resolved
/// symbol through `Scoping`.
pub(super) fn Fn(Body: &[Statement]) -> bbtree::unsync::BBTreeSet<String> {
	let mut Names: bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	for Each in Body {
		match Each {
			Statement::VariableDeclaration(Each) => {
				for Declarator in &Each.declarations {
					match &Declarator.id {
						Syntactic::TypeScript::Oxc::Ast::ast::BindingPattern::BindingIdentifier(
							Each,
						) => {
							Names.insert(Each.name.to_string());
						},

						_ => {},
					}
				}
			},

			Statement::ClassDeclaration(Each) => {
				match &Each.id {
					Some(Each) => {
						Names.insert(Each.name.to_string());
					},

					None => {},
				}
			},

			Statement::FunctionDeclaration(Each) => {
				match &Each.id {
					Some(Each) => {
						Names.insert(Each.name.to_string());
					},

					None => {},
				}
			},

			_ => {},
		}
	}

	Names
}

use Syntactic::TypeScript::Oxc::Ast::ast::Statement;
