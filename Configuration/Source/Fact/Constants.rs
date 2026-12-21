//! # Fact::Constants: the upstream exported constants Land mirrors
//!
//! ## Contract
//!
//! - `Pointers`: the hand-authored pointer list of `(Relative file suffix,
//!   symbols)` pairs; each entry names one upstream file (matched by suffix
//!   against the scan's root-relative path) and the exported constants Land
//!   reads from it.
//! - `Row`: `{ Name, Value, Family, Origin }` where `Family` is the pointer's
//!   file suffix, `Value` is the resolved string constant and `Origin` is the
//!   `<file>:<line>` of the declaring initializer.
//! - `From(Text, Program, Relative) -> Vec<Row>`: resolves every requested
//!   symbol of the matching pointer entry through a top-level constant table; a
//!   value resolves through a string literal, a template (substitution-free or
//!   with identifier expressions), a constant identifier, `a + b` or
//!   parentheses around one of those.
//! - `MUST` carry the origin of every row so a consumer can point back to the
//!   upstream declaration (mechanism: `Origin`).
//! - Refuses a symbol that is absent or cannot be resolved by skipping it
//!   (mechanism: `Option`/`continue`), never by guessing.
//!
//! ## Limits
//!
//! - Reads only top-level declarations of the one matching file; an imported
//!   constant or a spread is not followed.
//! - Does not evaluate arbitrary expressions: only literals, templates,
//!   identifiers and `+` concatenation.
//!
//! Because: the managed-settings and workspace paths are upstream knowledge;
//! a pointer list lets the build re-derive them whenever VSCode updates the
//! declaring file.

use std::collections::BTreeMap;

use oxc_ast::ast::{
	BinaryOperator,
	BindingPattern,
	Declaration,
	Expression,
	Program,
	Statement,
	TemplateLiteral,
	VariableDeclaration,
};
use oxc_span::GetSpan;

/// The hand-authored pointer list: each entry is the suffix of one upstream
/// file and the exported constant names read from it.
pub const Pointers:&[(&str, &[&str])] = &[
	(
		"platform/policy/common/copilotManagedSettings.ts",
		&[
			"MANAGED_SETTINGS_MACOS_FILE_PATH",
			"MANAGED_SETTINGS_LINUX_FILE_PATH",
			"MANAGED_SETTINGS_WINDOWS_DIR",
		],
	),
	(
		"workbench/services/configuration/common/configuration.ts",
		&[
			"FOLDER_CONFIG_FOLDER_NAME",
			"FOLDER_SETTINGS_NAME",
			"FOLDER_SETTINGS_PATH",
			"TASKS_CONFIGURATION_KEY",
			"LAUNCH_CONFIGURATION_KEY",
		],
	),
	(
		"workbench/services/preferences/common/preferences.ts",
		&["FOLDER_SETTINGS_PATH", "SETTINGS_AUTHORITY"],
	),
	(
		"platform/extensionManagement/common/extensionManagement.ts",
		&[
			"DISABLED_EXTENSIONS_STORAGE_PATH",
			"ENABLED_EXTENSIONS_STORAGE_PATH",
		],
	),
	(
		"workbench/services/extensionRecommendations/common/workspaceExtensionsConfig.ts",
		&["EXTENSIONS_CONFIG"],
	),
];

/// One upstream constant reflected with its declaring family and origin.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Row {
	/// The constant name (e.g. `FOLDER_SETTINGS_PATH`).
	pub Name:String,

	/// The resolved string value.
	pub Value:String,

	/// The pointer's file suffix the constant comes from.
	pub Family:String,

	/// The upstream origin: `<Relative>:<line>`.
	pub Origin:String,
}

/// Whether the root-relative path matches one of the pointer files.
pub fn Matches(Relative:&str) -> bool {
	Pointers.iter().any(|(Suffix, _)| Relative.ends_with(Suffix))
}

/// Collect the requested constants of the pointer entry matching `Relative`.
pub fn From(Text:&str, Program:&Program<'_>, Relative:&str) -> Vec<Row> {
	let Some((Suffix, Symbols)) =
		Pointers.iter().find(|(Suffix, _)| Relative.ends_with(Suffix))
	else {
		return Vec::new();
	};

	let mut Constants:BTreeMap<String, (String, u32)> = BTreeMap::new();

	// One pass over the top-level declarations, in declaration order: a
	// constant can refer to an earlier one (e.g. a template built from two
	// folder names).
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

			let Table:BTreeMap<String, String> = Constants
				.iter()
				.map(|(Name, (Value, _))| (Name.clone(), Value.clone()))
				.collect();

			let Some(Value) = Resolve(Init, &Table) else {
				continue;
			};

			Constants.insert(
				Ident.name.as_str().to_string(),
				(Value, Init.span().start),
			);
		}
	}

	let mut Out:Vec<Row> = Vec::new();

	for Symbol in Symbols.iter() {
		let Some((Value, Offset)) = Constants.get(*Symbol) else {
			continue;
		};

		Out.push(Row {
			Name:(*Symbol).to_string(),

			Value:Value.clone(),

			Family:(*Suffix).to_string(),

			Origin:Origin(Text, Relative, *Offset),
		});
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

/// Resolve one constant expression through the constant table.
fn Resolve(
	Expression:&Expression<'_>,

	Constants:&BTreeMap<String, String>,
) -> Option<String> {
	match Expression {
		Expression::StringLiteral(Lit) => {
			Lit.value.as_str().map(|Each| Each.to_string())
		},

		Expression::TemplateLiteral(Lit) => Template_Value(Lit, Constants),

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

		_ => None,
	}
}

/// Resolve a template literal: each quasi's cooked text plus each
/// substitution resolved through the constant table.
fn Template_Value(
	Template:&TemplateLiteral<'_>,

	Constants:&BTreeMap<String, String>,
) -> Option<String> {
	let mut Out = String::new();

	for (Index, Quasi) in Template.quasis.iter().enumerate() {
		let Cooked = Quasi.value.cooked.as_ref()?.as_str()?;

		Out.push_str(Cooked);

		if let Some(Sub) = Template.expressions.get(Index) {
			Out.push_str(&Resolve(Sub, Constants)?);
		}
	}

	Some(Out)
}

/// The `<file>:<line>` origin of one byte offset.
fn Origin(Text:&str, Relative:&str, Offset:u32) -> String {
	let End = (Offset as usize).min(Text.len());

	let Line = Text[..End].bytes().filter(|Each| *Each == b'\n').count() + 1;

	format!("{Relative}:{Line}")
}
