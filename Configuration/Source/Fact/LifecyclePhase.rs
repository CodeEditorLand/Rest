//! # Fact::LifecyclePhase: VS Code's `LifecyclePhase` enum reflected as rows
//!
//! ## Contract
//!
//! - `Pointer`: the upstream VS Code file this collector reads
//!   (`vs/workbench/services/lifecycle/common/lifecycle.ts`).
//! - `Fn(<source path>) -> Result<Vec<Row>, String>`: reads the upstream file,
//!   parses it with OXC and reflects every member of the `LifecyclePhase` enum
//!   into `Common::LifecyclePhase::Row::Row`: `Name` (the enum member name),
//!   `Value` (its numeric value) and `Origin`
//!   (`vs/workbench/services/lifecycle/common/lifecycle.ts:<line>` of the
//!   declaring member).
//! - `Write(<dir>, <rows>) -> Result<usize, String>`: writes the rows to
//!   `<dir>/lifecyclePhase.json` with the same pretty JSON style as
//!   `FactTable::Tree`.
//! - `MUST` carry the origin of every row so a consumer can point back to the
//!   upstream enum member (mechanism: `Origin`).
//! - `MUST` keep declaration order (mechanism: iterate the enum body in source
//!   order).
//! - Refuses a non-numeric member by skipping it (mechanism: `Option`/
//!   `continue`), never by guessing; refuses an unreadable or unparsable file
//!   with `Err`.
//!
//! ## Limits
//!
//! - Reads only a top-level `LifecyclePhase` enum declaration with numeric
//!   initializers; computed or string-valued members are skipped.
//! - Runs as a side pass from `CLI::Run::Fact::Fn` into the generated fact tree
//!   rather than through `Fact::Scan`.
//!
//! Because: Mountain's lifecycle phases are VS Code's `LifecyclePhase` values;
//! reflecting them keeps Mountain from hand-writing a second table.

use std::path::{Path, PathBuf};

use oxc_ast::ast::{
	Declaration,
	Expression,
	Program,
	Statement,
	TSEnumDeclaration,
	TSEnumMemberName,
};
use oxc_span::GetSpan;

/// The upstream pointer of the VS Code file this collector reads.
pub const Pointer:&str = "vs/workbench/services/lifecycle/common/lifecycle.ts";

/// The upstream enum this collector reflects.
const Enum:&str = "LifecyclePhase";

/// Reflect VS Code's `LifecyclePhase` enum into name/value/origin rows.
///
/// # Errors
///
/// Returns a message when the source file cannot be read or parsed.
pub fn Fn(
	Source:&Path,
) -> Result<Vec<Common::LifecyclePhase::Row::Row>, String> {
	let Source = Resolve(Source)?;

	let Text = std::fs::read_to_string(&Source).map_err(|Cause| {
		format!("lifecycle phase {}: {Cause}", Source.display())
	})?;

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed =
		oxc_parser::Parser::new(&Allocator, &Text, oxc_span::SourceType::ts())
			.parse();

	if !Parsed.diagnostics.is_empty() {
		return Err(format!(
			"lifecycle phase {}: parse failed",
			Source.display()
		));
	}

	Ok(From(&Text, &Parsed.program))
}

/// Write the reflected rows to `<Dir>/lifecyclePhase.json`.
///
/// # Errors
///
/// Returns a message when the directory or table file cannot be written.
pub fn Write(
	Dir:&Path,

	Rows:&[Common::LifecyclePhase::Row::Row],
) -> Result<usize, String> {
	std::fs::create_dir_all(Dir)
		.map_err(|Cause| format!("fact tree dir {}: {Cause}", Dir.display()))?;

	let Text = serde_json::to_string_pretty(Rows)
		.map_err(|Cause| format!("fact tree lifecyclePhase: {Cause}"))?;

	std::fs::write(Dir.join("lifecyclePhase.json"), Text)
		.map_err(|Cause| format!("fact tree write lifecyclePhase: {Cause}"))?;

	Ok(Rows.len())
}

/// Collect every member of the `LifecyclePhase` enum from one parsed program.
pub fn From(
	Text:&str,

	Program:&Program<'_>,
) -> Vec<Common::LifecyclePhase::Row::Row> {
	for Each in &Program.body {
		let Some(Decl) = Enum_Of(Each) else {
			continue;
		};

		if Decl.id.name.as_str() != Enum {
			continue;
		}

		return Rows_Of(Decl, Text);
	}

	Vec::new()
}

/// The enum declaration a top-level statement holds: a bare enum or an
/// `export enum` (`Statement::ExportDeclaration`).
fn Enum_Of<'a>(
	Statement:&'a Statement<'a>,
) -> Option<&'a TSEnumDeclaration<'a>> {
	match Statement {
		Statement::TSEnumDeclaration(Decl) => Some(Decl.as_ref()),

		Statement::ExportDeclaration(Export) => {
			match &Export.declaration {
				Declaration::TSEnumDeclaration(Decl) => Some(Decl.as_ref()),

				_ => None,
			}
		},

		_ => None,
	}
}

/// Build the rows of one enum body in declaration order.
fn Rows_Of(
	Decl:&TSEnumDeclaration<'_>,

	Text:&str,
) -> Vec<Common::LifecyclePhase::Row::Row> {
	let mut Out:Vec<Common::LifecyclePhase::Row::Row> = Vec::new();

	for Member in &Decl.body.members {
		let Name = match &Member.id {
			TSEnumMemberName::Identifier(Ident) => {
				Ident.name.as_str().to_string()
			},

			TSEnumMemberName::String(Lit) => {
				match Lit.value.as_str() {
					Some(Value) => Value.to_string(),

					None => continue,
				}
			},

			_ => continue,
		};

		let Some(Expression::NumericLiteral(Lit)) = &Member.initializer else {
			continue;
		};

		if Lit.value < 0.0
			|| Lit.value.fract() != 0.0
			|| Lit.value > u32::MAX as f64
		{
			continue;
		}

		Out.push(Common::LifecyclePhase::Row::Row {
			Name,

			Value:Lit.value as u32,

			Origin:Origin(Text, Member.span().start),
		});
	}

	Out
}

/// Resolve a relative source path against the current directory.
fn Resolve(Source:&Path) -> Result<PathBuf, String> {
	if Source.is_absolute() {
		return Ok(Source.to_path_buf());
	}

	std::env::current_dir()
		.map(|Dir| Dir.join(Source))
		.map_err(|Cause| format!("lifecycle phase cwd: {Cause}"))
}

/// The `<file>:<line>` origin of one byte offset.
fn Origin(Text:&str, Offset:u32) -> String {
	let End = (Offset as usize).min(Text.len());

	let Line = Text[..End].bytes().filter(|Each| *Each == b'\n').count() + 1;

	format!("{Pointer}:{Line}")
}
