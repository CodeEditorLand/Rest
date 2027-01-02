//! # Fact::Upstream::PromptLocations::Fn: collect the prompt and agent paths
//!
//! ## Contract
//!
//! - `Fn(<Text>, &Program, <Relative>) ->
//!   Vec<Common::Agent::Directory::Type::Row::TypeRowRow>`: resolves every
//!   top-level `const NAME = '...'` string and every top-level `const NAME = [
//!   { path, source, storage } ]` row; a `path` resolves through a string
//!   literal, a substitution-free template, a constant identifier, `a + b` or
//!   parentheses around one of those.
//! - `MUST` carry the symbol origin of every row as
//!   `<Relative>#<Family>.<Name>` (the declaring file plus declaration family
//!   and name) so a consumer can point back to the upstream declaration.
//! - `MUST` keep declaration order: constants first, then array rows in array
//!   order.
//! - Refuses a row whose `path` cannot be resolved by skipping it.
//!
//! ## Limits
//!
//! - Reads only top-level declarations of the one file; an imported constant or
//!   a spread into an array is not followed.
//! - Does not evaluate arbitrary expressions: only literals, plain templates,
//!   identifiers and `+` concatenation.

/// Collect every prompt and agent path the pointer file declares.
pub fn Fn<'a>(
	_Text: &str,

	Program: &Program<'a>,

	Relative: &str,
) -> Vec<Common::Agent::Directory::Type::Row::TypeRowRow> {
	let mut Constants: BBTreeMap<String, String> = BBTreeMap::new();

	let mut Out: Vec<Common::Agent::Directory::Type::Row::TypeRowRow> =
		Vec::new();

	// Pass 1: top-level string constants (`const NAME = '...'`, bare or
	// exported).
	for Each in &Program.body {
		let Some(Decl) =
			crate::Fact::Analysis::Match::Extract::Declaration::Fn(Each)
		else {
			continue;
		};

		for Declarator in &Decl.declarations {
			let BindingPattern::BindingIdentifier(Ident) = &Declarator.id
			else {
				continue;
			};

			let Some(Init) = &Declarator.init else {
				continue;
			};

			let Some(Value) = Literal::Fn(Init) else {
				continue;
			};

			let Name = Ident.name.as_str().to_string();

			Constants.insert(Name.clone(), Value.clone());

			// Only folder constants are path rows; file names, extensions and
			// other constants stay in the table for resolution.
			if !Name.contains(Folder_Marker::Const) {
				continue;
			}

			let Origin = format!("{Relative}#{}.{}", Family::Const, Name);

			Out.push(Common::Agent::Directory::Type::Row::TypeRowRow {
				Family: String::from(Family::Const),

				Name,

				Path: Value,

				Source: String::new(),

				Storage: String::new(),

				Origin,
			});
		}
	}

	// Pass 2: `{ path, source, storage }` rows of a top-level array.
	for Each in &Program.body {
		let Some(Decl) =
			crate::Fact::Analysis::Match::Extract::Declaration::Fn(Each)
		else {
			continue;
		};

		for Declarator in &Decl.declarations {
			let BindingPattern::BindingIdentifier(Ident) = &Declarator.id
			else {
				continue;
			};

			let Some(Expression::ArrayExpression(Array)) = &Declarator.init
			else {
				continue;
			};

			let Family = Ident.name.as_str().to_string();

			for (Index, Element) in Array.elements.iter().enumerate() {
				let ArrayExpressionElement::ObjectExpression(Object) = Element
				else {
					continue;
				};

				let mut Path: Option<String> = None;

				let mut Source = String::new();

				let mut Storage = String::new();

				for Prop in &Object.properties {
					let ObjectPropertyKind::ObjectProperty(Prop) = Prop else {
						continue;
					};

					let PropertyKey::StaticIdentifier(Key) = &Prop.key else {
						continue;
					};

					match Key.name.as_str() {
						Key_Path::Const => {
							Path = Resolve::Fn(&Prop.value, &Constants);
						},

						Key_Source::Const => {
							Source =
								Member::Fn(&Prop.value).unwrap_or_default();
						},

						Key_Storage::Const => {
							Storage =
								Member::Fn(&Prop.value).unwrap_or_default();
						},

						_ => {},
					}
				}

				let Some(Path) = Path else {
					continue;
				};

				let Name = format!("{Family}[{Index}]");

				let Origin = format!("{Relative}#{Family}.{Name}");

				Out.push(Common::Agent::Directory::Type::Row::TypeRowRow {
					Family: Family.clone(),

					Name,

					Path,

					Source,

					Storage,

					Origin,
				});
			}
		}
	}

	Out
}

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::Oxc::Ast::ast::{
	ArrayExpressionElement,
	BindingPattern,
	Expression,
	ObjectPropertyKind,
	Program,
	PropertyKey,
};

use super::{
	Family,
	Literal,
	Member,
	Resolve,
	Spelling::{Folder_Marker, Key_Path, Key_Source, Key_Storage},
};
