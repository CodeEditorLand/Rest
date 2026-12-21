//! # Fact::PromptLocations: the prompt and agent source folders VSCode declares
//!
//! ## Contract
//!
//! - `Pointer`: the suffix of the one upstream file this collector reads
//!   (`promptSyntax/config/promptFileLocations.ts`); the scan runs this
//!   collector only on that file (mechanism: the suffix check in
//!   `Fact::Scan::Collect`).
//! - `Row`: `Common::Agent::Directory::Row`, the one record type the producer
//!   (this collector) and the consumer (Maintain's build) share: `Family` (the
//!   declaring array name, or `Folder` for a top-level string constant), `Name`
//!   (the constant name or `Array[index]`), `Path` (the resolved path string),
//!   `Source` and `Storage` (the enum member names the row declares, empty for
//!   a constant) and `Origin` (`<file>:<line>` of the declaring expression).
//! - `From(Text, Program, Relative) -> Vec<Row>`: resolves every top-level
//!   `const NAME = '...'` string and every top-level `const NAME = [ { path,
//!   source, storage } ]` row; a `path` resolves through a string literal, a
//!   substitution-free template, a constant identifier, `a + b` or parentheses
//!   around one of those.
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

use std::collections::BTreeMap;

use oxc_ast::ast::{
	ArrayExpressionElement,
	BinaryOperator,
	BindingPattern,
	Declaration,
	Expression,
	ObjectPropertyKind,
	Program,
	PropertyKey,
	Statement,
	VariableDeclaration,
};
use oxc_span::GetSpan;

/// The suffix of the upstream file this collector reads.
pub const Pointer:&str = "promptSyntax/config/promptFileLocations.ts";

/// The family name of a top-level folder constant row.
pub const Family_Folder:&str = "Folder";

/// The marker a constant name carries when it names a folder.
const Folder_Marker:&str = "_FOLDER";

/// The object keys of a `{ path, source, storage }` row.
const Key_Path:&str = "path";

const Key_Source:&str = "source";

const Key_Storage:&str = "storage";

/// Collect every prompt and agent path the pointer file declares.
pub fn From<'a>(
	Text:&str,

	Program:&Program<'a>,

	Relative:&str,
) -> Vec<Common::Agent::Directory::Row> {
	let mut Constants:BTreeMap<String, String> = BTreeMap::new();

	let mut Out:Vec<Common::Agent::Directory::Row> = Vec::new();

	// Pass 1: top-level string constants (`const NAME = '...'`, bare or
	// exported).
	for Each in &Program.body {
		let Some(Decl) = Declarations(Each) else {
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

			let Some(Value) = Literal(Init) else {
				continue;
			};

			let Name = Ident.name.as_str().to_string();

			Constants.insert(Name.clone(), Value.clone());

			// Only folder constants are path rows; file names, extensions and
			// other constants stay in the table for resolution.
			if !Name.contains("_FOLDER") {
				continue;
			}

			Out.push(Common::Agent::Directory::Row {
				Family:String::from(Family_Folder),

				Name,

				Path:Value,

				Source:String::new(),

				Storage:String::new(),

				Origin:Origin(Text, Relative, Init.span().start),
			});
		}
	}

	// Pass 2: `{ path, source, storage }` rows of a top-level array.
	for Each in &Program.body {
		let Some(Decl) = Declarations(Each) else {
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
						"path" => {
							Path = Resolve(&Prop.value, &Constants);

							Offset = Prop.value.span().start;
						},

						"source" => {
							Source = Member(&Prop.value).unwrap_or_default();
						},

						"storage" => {
							Storage = Member(&Prop.value).unwrap_or_default();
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

					Origin:Origin(Text, Relative, Offset),
				});
			}
		}
	}

	Out
}

/// The variable declaration a top-level statement holds: a bare `const`/`let`
/// or an `export const`/`export let` (`Statement::ExportDeclaration`).
fn Declarations<'a>(
	Statement:&'a Statement<'a>,
) -> Option<&'a VariableDeclaration<'a>> {
	match Statement {
		Statement::VariableDeclaration(Decl) => Some(Decl.as_ref()),

		Statement::ExportDeclaration(Export) => {
			match &Export.declaration {
				Declaration::VariableDeclaration(Decl) => Some(Decl.as_ref()),

				_ => None,
			}
		},

		_ => None,
	}
}

/// The string a literal or substitution-free template holds.
fn Literal(Expression:&Expression<'_>) -> Option<String> {
	match Expression {
		Expression::StringLiteral(Lit) => {
			Lit.value.as_str().map(|Each| Each.to_string())
		},

		Expression::TemplateLiteral(Template)
			if Template.expressions.is_empty() =>
		{
			Template
				.quasis
				.first()
				.and_then(|Each| Each.value.cooked)
				.and_then(|Each| Each.as_str())
				.map(str::to_string)
		},

		_ => None,
	}
}

/// Resolve one path expression through the constant table.
fn Resolve(
	Expression:&Expression<'_>,

	Constants:&BTreeMap<String, String>,
) -> Option<String> {
	match Expression {
		Expression::Identifier(Ident) => {
			Constants.get(Ident.name.as_str()).cloned()
		},

		Expression::BinaryExpression(Bin)
			if matches!(Bin.operator, BinaryOperator::Addition) =>
		{
			let Left = Resolve(&Bin.left, Constants)?;

			let Right = Resolve(&Bin.right, Constants)?;

			Some(format!("{Left}{Right}"))
		},

		Expression::ParenthesizedExpression(Paren) => {
			Resolve(&Paren.expression, Constants)
		},

		Other => Literal(Other),
	}
}

/// The member name a `source` or `storage` expression names.
fn Member(Expression:&Expression<'_>) -> Option<String> {
	match Expression {
		Expression::StaticMemberExpression(Each) => {
			Some(Each.property.name.as_str().to_string())
		},

		Expression::Identifier(Each) => Some(Each.name.as_str().to_string()),

		_ => None,
	}
}

/// The `<file>:<line>` origin of one byte offset.
fn Origin(Text:&str, Relative:&str, Offset:u32) -> String {
	let End = (Offset as usize).min(Text.len());

	let Line = Text[..End].bytes().filter(|Each| *Each == b'\n').count() + 1;

	format!("{Relative}:{Line}")
}
