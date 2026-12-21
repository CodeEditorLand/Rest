//! # Fact::RouteShell: the Sky shell variants mapped onto Wind's routes
//!
//! ## Contract
//!
//! - `Pointer`: the upstream Sky file this collector reads
//!   (`Element/Sky/Source/Shell/RouteShell.ts`); `CatalogPointer` names Wind's
//!   route catalog (`Element/Wind/Source/Configuration/RouteCatalog.ts`) used
//!   for the embedder column.
//! - `Fn(<Sky path>) -> Result<Vec<Row>, String>`: reads the two upstream
//!   files, parses them with OXC and reflects every `ShellTable` row into
//!   `Common::RouteShell::Row::Row`: `Variant`, `Page`, `RouteID`, `Routes`,
//!   `Boot`, `PackName`, `Desktop` (the embedder derived from the route's
//!   `Shape.Shell`: `desktop` for `Electron`/`Tauri`, else `browser`) and
//!   `Origin` (`Element/Sky/Source/Shell/RouteShell.ts:<line>` of the declaring
//!   `Row(...)` call).
//! - `Write(<dir>, <rows>) -> Result<usize, String>`: writes the rows to
//!   `<dir>/routeShell.json` with the same pretty JSON style as
//!   `FactTable::Tree`.
//! - `MUST` carry the origin of every row so a consumer can point back to the
//!   upstream `ShellTable` entry (mechanism: `Origin`).
//! - `MUST` keep declaration order (mechanism: iterate the object properties in
//!   source order).
//! - Refuses a malformed row by skipping it (mechanism: `Option`/`continue`),
//!   never by guessing; refuses an unreadable or unparsable file with `Err`.
//!
//! ## Limits
//!
//! - Reads only top-level `ShellTable` and `RouteCatalog` object literals;
//!   spreads, computed keys and imported rows are not followed.
//! - `RouteShell.ts` lies outside Rest's pinned VS Code source scan, so this
//!   collector runs as a side pass from `CLI::Run::Fact::Fn`, not from
//!   `Fact::Scan`.
//!
//! Because: Sky owns the shell-to-route mapping and Wind owns the route shapes;
//! reflecting both keeps Rest from hand-writing a second table.

use std::{
	collections::BTreeMap,
	path::{Path, PathBuf},
};

use oxc_ast::ast::{
	Argument,
	ArrayExpressionElement,
	BindingPattern,
	CallExpression,
	Declaration,
	Expression,
	ObjectExpression,
	ObjectPropertyKind,
	Program,
	PropertyKey,
	Statement,
	VariableDeclaration,
};
use oxc_span::GetSpan;

/// The Land-relative path of the Sky file this collector reads.
pub const Pointer:&str = "Element/Sky/Source/Shell/RouteShell.ts";

/// The Land-relative path of Wind's route catalog used for `Desktop`.
pub const CatalogPointer:&str =
	"Element/Wind/Source/Configuration/RouteCatalog.ts";

/// The embedder identifier for Electron and Tauri shells.
const Embedder_Desktop:&str = "desktop";

/// The embedder identifier for every other shell.
const Embedder_Browser:&str = "browser";

/// Reflect Sky's `ShellTable` rows and Wind's route embedders.
pub fn Fn(Sky:&Path) -> Result<Vec<Common::RouteShell::Row::Row>, String> {
	let Sky = Resolve(Sky)?;

	let Text = std::fs::read_to_string(&Sky)
		.map_err(|Cause| format!("route shell {}: {Cause}", Sky.display()))?;

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed =
		oxc_parser::Parser::new(&Allocator, &Text, oxc_span::SourceType::ts())
			.parse();

	if !Parsed.diagnostics.is_empty() {
		return Err(format!("route shell {}: parse failed", Sky.display()));
	}

	let Catalog = Catalog_Of(&Sky)?;

	Ok(From(&Text, &Parsed.program, Pointer, &Catalog))
}

/// Write the reflected rows to `<Dir>/routeShell.json`.
///
/// # Errors
///
/// Returns a message when the directory or table file cannot be written.
pub fn Write(
	Dir:&Path,

	Rows:&[Common::RouteShell::Row::Row],
) -> Result<usize, String> {
	std::fs::create_dir_all(Dir)
		.map_err(|Cause| format!("fact tree dir {}: {Cause}", Dir.display()))?;

	let Text = serde_json::to_string_pretty(Rows)
		.map_err(|Cause| format!("fact tree routeShell: {Cause}"))?;

	std::fs::write(Dir.join("routeShell.json"), Text)
		.map_err(|Cause| format!("fact tree write routeShell: {Cause}"))?;

	Ok(Rows.len())
}

/// Collect every `ShellTable` row from one parsed `RouteShell.ts` program.
pub fn From<'a>(
	Text:&str,

	Program:&Program<'a>,

	Relative:&str,

	Catalog:&BTreeMap<String, String>,
) -> Vec<Common::RouteShell::Row::Row> {
	for Each in &Program.body {
		let Some(Decl) = Declarations(Each) else {
			continue;
		};

		for Declarator in &Decl.declarations {
			let BindingPattern::BindingIdentifier(Ident) = &Declarator.id
			else {
				continue;
			};

			if Ident.name.as_str() != "ShellTable" {
				continue;
			}

			let Some(Expression::ObjectExpression(Table)) = &Declarator.init
			else {
				continue;
			};

			return Rows_Of(Table, Text, Relative, Catalog);
		}
	}

	Vec::new()
}

/// Resolve a relative Sky path against the current directory.
fn Resolve(Sky:&Path) -> Result<PathBuf, String> {
	if Sky.is_absolute() {
		return Ok(Sky.to_path_buf());
	}

	std::env::current_dir()
		.map(|Dir| Dir.join(Sky))
		.map_err(|Cause| format!("route shell cwd: {Cause}"))
}

/// Find and parse Wind's route catalog above the Sky file.
fn Catalog_Of(Sky:&Path) -> Result<BTreeMap<String, String>, String> {
	let Catalog = Sky
		.ancestors()
		.map(|Each| Each.join(CatalogPointer))
		.find(|Each| Each.is_file())
		.ok_or_else(|| {
			format!("route catalog not found above {}", Sky.display())
		})?;

	let Text = std::fs::read_to_string(&Catalog).map_err(|Cause| {
		format!("route catalog {}: {Cause}", Catalog.display())
	})?;

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed =
		oxc_parser::Parser::new(&Allocator, &Text, oxc_span::SourceType::ts())
			.parse();

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"route catalog {}: parse failed",
			Catalog.display()
		));
	}

	Ok(Shapes(&Parsed.program))
}

/// The `RouteID -> Shape.Shell` map from a parsed `RouteCatalog.ts` program.
fn Shapes(Program:&Program<'_>) -> BTreeMap<String, String> {
	let mut Out:BTreeMap<String, String> = BTreeMap::new();

	for Each in &Program.body {
		let Some(Decl) = Declarations(Each) else {
			continue;
		};

		for Declarator in &Decl.declarations {
			let BindingPattern::BindingIdentifier(Ident) = &Declarator.id
			else {
				continue;
			};

			if Ident.name.as_str() != "RouteCatalog" {
				continue;
			}

			let Some(Expression::ObjectExpression(Table)) = &Declarator.init
			else {
				continue;
			};

			for TableProp in &Table.properties {
				let ObjectPropertyKind::ObjectProperty(TableProp) = TableProp
				else {
					continue;
				};

				let Some(ID) = Key_Name(&TableProp.key) else {
					continue;
				};

				let Expression::ObjectExpression(Entry) = &TableProp.value
				else {
					continue;
				};

				for EntryProp in &Entry.properties {
					let ObjectPropertyKind::ObjectProperty(EntryProp) =
						EntryProp
					else {
						continue;
					};

					if Key_Name(&EntryProp.key).as_deref() != Some("Shape") {
						continue;
					}

					let Expression::ObjectExpression(Shape) = &EntryProp.value
					else {
						continue;
					};

					for ShapeProp in &Shape.properties {
						let ObjectPropertyKind::ObjectProperty(ShapeProp) =
							ShapeProp
						else {
							continue;
						};

						if Key_Name(&ShapeProp.key).as_deref() != Some("Shell")
						{
							continue;
						}

						if let Some(Shell) = String_Of(&ShapeProp.value) {
							Out.insert(ID.clone(), Shell);
						}
					}
				}
			}
		}
	}

	Out
}

/// Build the rows of a `ShellTable` object expression in source order.
fn Rows_Of(
	Table:&ObjectExpression<'_>,

	Text:&str,

	Relative:&str,

	Catalog:&BTreeMap<String, String>,
) -> Vec<Common::RouteShell::Row::Row> {
	let mut Out:Vec<Common::RouteShell::Row::Row> = Vec::new();

	for RowProp in &Table.properties {
		let ObjectPropertyKind::ObjectProperty(RowProp) = RowProp else {
			continue;
		};

		let Some(Key) = Key_Name(&RowProp.key) else {
			continue;
		};

		let Expression::CallExpression(Call) = &RowProp.value else {
			continue;
		};

		let Some(mut Row) = Row_Of(&Key, Call, Catalog) else {
			continue;
		};

		Row.Origin = Origin(Text, Relative, RowProp.value.span().start);

		Out.push(Row);
	}

	Out
}

/// Build one row from a `Row(Variant, Page, RouteID, Routes, Extra?)` call.
fn Row_Of(
	Key:&str,

	Call:&CallExpression<'_>,

	Catalog:&BTreeMap<String, String>,
) -> Option<Common::RouteShell::Row::Row> {
	if !Is_Row(&Call.callee) {
		return None;
	}

	let Variant =
		Arg_String(Call.arguments.first()?).unwrap_or_else(|| Key.to_string());

	let Page = Arg_String(Call.arguments.get(1)?)?;

	let RouteID = Arg_String(Call.arguments.get(2)?)?;

	let Routes = Arg_Routes(Call.arguments.get(3)?)?;

	let mut Boot = false;

	let mut PackName = String::new();

	if let Some(Extra) = Call.arguments.get(4) {
		let Argument::ObjectExpression(Object) = Extra else {
			return None;
		};

		for ExtraProp in &Object.properties {
			let ObjectPropertyKind::ObjectProperty(ExtraProp) = ExtraProp
			else {
				continue;
			};

			let Some(Key) = Key_Name(&ExtraProp.key) else {
				continue;
			};

			match Key.as_str() {
				"Boot" => Boot = Bool_Of(&ExtraProp.value).unwrap_or(false),

				"PackName" => {
					PackName = String_Of(&ExtraProp.value).unwrap_or_default();
				},

				_ => {},
			}
		}
	}

	let Desktop = Embedder(Catalog.get(&RouteID).map(String::as_str));

	Some(Common::RouteShell::Row::Row {
		Variant,

		Page,

		RouteID,

		Routes,

		Boot,

		PackName,

		Desktop,

		Origin:String::new(),
	})
}

/// Whether a call callee is the `Row` helper.
fn Is_Row(Callee:&Expression<'_>) -> bool {
	match Callee {
		Expression::Identifier(Ident) => Ident.name.as_str() == "Row",

		_ => false,
	}
}

/// The embedder identifier for a route's `Shape.Shell`.
fn Embedder(Shell:Option<&str>) -> String {
	match Shell {
		Some("Electron") | Some("Tauri") => Embedder_Desktop.to_string(),

		_ => Embedder_Browser.to_string(),
	}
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

/// The property key name, bare (`Browser`) or quoted (`"Bundled/Browser"`).
fn Key_Name(Key:&PropertyKey<'_>) -> Option<String> {
	match Key {
		PropertyKey::StaticIdentifier(One) => {
			Some(One.name.as_str().to_string())
		},

		PropertyKey::StaticStringLiteral(One) => {
			One.value.as_str().map(str::to_string)
		},

		_ => None,
	}
}

/// The string a call argument holds.
fn Arg_String(Arg:&Argument<'_>) -> Option<String> {
	match Arg {
		Argument::StringLiteral(Lit) => Lit.value.as_str().map(str::to_string),

		_ => None,
	}
}

/// The route id array a call argument holds.
fn Arg_Routes(Arg:&Argument<'_>) -> Option<Vec<String>> {
	let Argument::ArrayExpression(Array) = Arg else {
		return None;
	};

	let mut Out:Vec<String> = Vec::new();

	for Element in &Array.elements {
		let ArrayExpressionElement::StringLiteral(Lit) = Element else {
			continue;
		};

		let Some(Value) = Lit.value.as_str() else {
			continue;
		};

		Out.push(Value.to_string());
	}

	Some(Out)
}

/// The string an expression holds.
fn String_Of(Expression:&Expression<'_>) -> Option<String> {
	match Expression {
		Expression::StringLiteral(Lit) => {
			Lit.value.as_str().map(str::to_string)
		},

		_ => None,
	}
}

/// The boolean an expression holds.
fn Bool_Of(Expression:&Expression<'_>) -> Option<bool> {
	match Expression {
		Expression::BooleanLiteral(Lit) => Some(Lit.value),

		_ => None,
	}
}

/// The `<file>:<line>` origin of one byte offset.
fn Origin(Text:&str, Relative:&str, Offset:u32) -> String {
	let End = (Offset as usize).min(Text.len());

	let Line = Text[..End].bytes().filter(|Each| *Each == b'\n').count() + 1;

	format!("{Relative}:{Line}")
}
