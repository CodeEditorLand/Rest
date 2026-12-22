//! # Fact::PromptLocations: the prompt and agent source folders VSCode declares
//!
//! ## Contract
//!
//! - Declares the leaves: `Pointer` (the upstream file suffix), `Family` (the
//!   folder family name), `Literal` (a literal or plain template), `Resolve`
//!   (one path expression through the table) and `Member` (the member name a
//!   `source`/`storage` names).
//! - `Fn(<Text>, &Program, <Relative>) -> Vec<Common::Agent::Directory::Row>`:
//!   resolves every top-level `const NAME = '...'` string and every top-level
//!   `const NAME = [ { path, source, storage } ]` row; a `path` resolves
//!   through a string literal, a substitution-free template, a constant
//!   identifier, `a + b` or parentheses around one of those.
//! - `MUST` carry the origin of every row so a consumer can point back to the
//!   upstream declaration (mechanism: `Origin`).
//! - `MUST` keep declaration order: constants first, then array rows in array
//!   order (mechanism: two passes over `Program.body`).
//! - Refuses a row whose `path` cannot be resolved by skipping it (mechanism:
//!   `Option`/`continue`), never by guessing.
//!
//! ## Limits
//!
//! - Reads only top-level declarations of the one file; an imported constant or
//!   a spread into an array is not followed.
//! - Does not evaluate arbitrary expressions: only literals, plain templates,
//!   identifiers and `+` concatenation.
//!
//! Because: the paths are upstream knowledge; a few lines (the pointer) let
//! the build re-derive them whenever VSCode updates the file.
//!
//! Implementation detail: `Folder_Marker`, `Key_Path`, `Key_Source` and
//! `Key_Storage` are the row's own spellings, used only by `Fn`.

pub mod Family;

pub mod Literal;

pub mod Member;

pub mod Pointer;

pub mod Resolve;

use std::collections::BTreeMap;

use oxc_ast::ast::{
	ArrayExpressionElement,
	BindingPattern,
	Expression,
	ObjectPropertyKind,
	Program,
	PropertyKey,
};
use oxc_span::GetSpan;

/// The marker a constant name carries when it names a folder.
const Folder_Marker:&str = "_FOLDER";

/// The object keys of a `{ path, source, storage }` row.
const Key_Path:&str = "path";

const Key_Source:&str = "source";

const Key_Storage:&str = "storage";

/// Collect every prompt and agent path the pointer file declares.
pub fn Fn<'a>(
	Text:&str,

	Program:&Program<'a>,

	Relative:&str,
) -> Vec<Common::Agent::Directory::Row> {
	let mut Constants:BTreeMap<String, String> = BTreeMap::new();

	let mut Out:Vec<Common::Agent::Directory::Row> = Vec::new();

	let Lines = crate::Fact::Match::Extract::Index::Struct::New(Text);

	// Pass 1: top-level string constants (`const NAME = '...'`, bare or
	// exported).
	for Each in &Program.body {
		let Some(Decl) = crate::Fact::Match::Extract::Declaration::Fn(Each)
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
			if !Name.contains(Folder_Marker) {
				continue;
			}

			Out.push(Common::Agent::Directory::Row {
				Family:String::from(Family::Const),

				Name,

				Path:Value,

				Source:String::new(),

				Storage:String::new(),

				Origin:crate::Fact::Match::Extract::Origin::Fn(
					&Lines,
					Relative,
					Init.span().start,
				),
			});
		}
	}

	// Pass 2: `{ path, source, storage }` rows of a top-level array.
	for Each in &Program.body {
		let Some(Decl) = crate::Fact::Match::Extract::Declaration::Fn(Each)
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

				let mut Path:Option<String> = None;

				let mut Source = String::new();

				let mut Storage = String::new();

				let mut Offset = Element.span().start;

				for Prop in &Object.properties {
					let ObjectPropertyKind::ObjectProperty(Prop) = Prop else {
						continue;
					};

					let PropertyKey::StaticIdentifier(Key) = &Prop.key else {
						continue;
					};

					match Key.name.as_str() {
						Key_Path => {
							Path = Resolve::Fn(&Prop.value, &Constants);

							Offset = Prop.value.span().start;
						},

						Key_Source => {
							Source =
								Member::Fn(&Prop.value).unwrap_or_default();
						},

						Key_Storage => {
							Storage =
								Member::Fn(&Prop.value).unwrap_or_default();
						},

						_ => {},
					}
				}

				let Some(Path) = Path else {
					continue;
				};

				Out.push(Common::Agent::Directory::Row {
					Family:Family.clone(),

					Name:format!("{Family}[{Index}]"),

					Path,

					Source,

					Storage,

					Origin:crate::Fact::Match::Extract::Origin::Fn(
						&Lines, Relative, Offset,
					),
				});
			}
		}
	}

	Out
}
