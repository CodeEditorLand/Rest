//! # Test::Configure: the option is selected by name, not by position
//!
//! ## Contract
//!
//! - Suite over `Configure::EditContext::Fn` on a synthetic `editorOptions.js`
//!   registration: flips `editContext` from `true` to `false`, prepends the
//!   marker, leaves a second run, another option name and an already-false
//!   default unchanged, and refuses a non-boolean default and a parse error.
//! - Suite over `Configure::Terminal::Default` on a synthetic schema: flips the
//!   `terminal.integrated.gpuAcceleration` default from `'auto'` to `'off'`,
//!   and leaves a second run, an unknown property and a missing default
//!   unchanged.
//! - `SelectedSchemaDispatchesToTerminal`: a `Subject::Schema` selection
//!   reaches `Terminal::Default` through `Configure::Selected`.
//! - `MUST NOT` overwrite a non-boolean default: `EditContext::Fn` returns an
//!   error (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Uses synthetic registration and schema text, not real upstream files.
//! - Does not test other option names or other schema properties beyond the
//!   fixtures it replaces in place.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use LibraryRest::Configure;

/// A registration shaped like `editorOptions.js`.
const Source:&str = concat!(
	"register(new EditorBooleanOption(\n",
	"    44,\n",
	"    'editContext',\n",
	"    true,\n",
	"    { description: 'x' }\n",
	"));\n",
);

/// `EditContext::Fn` prepends its marker and flips `editContext` to false.
#[test]
fn DefaultIsFlipped() {
	let Outcome = Configure::EditContext::Fn(Source, "editorOptions.js")
		.expect("the module parses")
		.expect("the option is present");

	assert!(Outcome.starts_with(Configure::EditContext::Marker));

	assert!(Outcome.contains("    'editContext',\n    false,"));

	assert!(!Outcome.contains("    true,"));
}

/// A second `EditContext::Fn` run returns `Ok(None)`.
#[test]
fn SecondRunIsUnchanged() {
	assert_eq!(
		Configure::EditContext::Fn(
			&Configure::EditContext::Fn(Source, "editorOptions.js")
				.expect("the module parses")
				.expect("the option is present"),
			"editorOptions.js"
		),
		Ok(None)
	);
}

/// A registration for another option id is not changed.
#[test]
fn OtherOptionIsNotFlipped() {
	assert_eq!(
		Configure::EditContext::Fn(
			&Source.replace("'editContext'", "'otherOption'"),
			"editorOptions.js"
		),
		Ok(None)
	);
}

/// A registration whose default is already false is left unchanged.
#[test]
fn AlreadyFalseIsUnchanged() {
	assert_eq!(
		Configure::EditContext::Fn(
			&Source.replace("    true,", "    false,"),
			"editorOptions.js"
		),
		Ok(None)
	);
}

/// A non-boolean default is refused with an error rather than overwritten.
#[test]
fn NonBooleanDefaultIsRefused() {
	assert!(
		Configure::EditContext::Fn(
			&Source.replace("    true,", "    maybe,"),
			"editorOptions.js"
		)
		.is_err(),
		"a non-boolean default is not overwritten"
	);
}

/// A source that does not parse is refused with an error.
#[test]
fn ParseErrorIsRefused() {
	assert!(
		Configure::EditContext::Fn("register(new ", "editorOptions.js")
			.is_err()
	);
}

/// A schema object shaped like `terminalConfiguration.js`: the setting id is
/// the property key and `default` is a member of its value.
const Schema:&str = concat!(
	"export const TerminalConfiguration = {\n",
	"    properties: {\n",
	"        'terminal.integrated.gpuAcceleration': {\n",
	"            type: 'string',\n",
	"            default: 'auto',\n",
	"        },\n",
	"    },\n",
	"};\n",
);

/// `Terminal::Default` prepends its marker and rewrites the string default.
#[test]
fn SchemaDefaultIsFlipped() {
	let Outcome = Configure::Terminal::Default(
		Schema,
		Configure::Terminal::Property,
		"auto",
		"off",
		Configure::Terminal::Marker,
	)
	.expect("the module parses")
	.expect("the property is present");

	assert!(Outcome.starts_with(Configure::Terminal::Marker));

	assert!(Outcome.contains("default: 'off'"));
}

/// A `Subject::Schema` selection reaches `Terminal::Default` through
/// `Configure::Selected`.
#[test]
fn SelectedSchemaDispatchesToTerminal() {
	let Selections = [Configure::Selection {
		Subject:Configure::Subject::Schema,

		Property:Configure::Terminal::Property.to_string(),

		Module:"vs/workbench/contrib/terminal/common/terminalConfiguration.js"
			.to_string(),
	}];

	let Outcome = Configure::Selected(
		&Selections,
		"vs/workbench/contrib/terminal/common/terminalConfiguration.js",
		Schema,
	)
	.expect("the module parses")
	.expect("the property is present");

	assert!(Outcome.starts_with(Configure::Terminal::Marker));

	assert!(Outcome.contains("default: 'off'"));
}

/// A second `Terminal::Default` run returns `Ok(None)`.
#[test]
fn SchemaDefaultSecondRunIsUnchanged() {
	assert_eq!(
		Configure::Terminal::Default(
			&Configure::Terminal::Default(
				Schema,
				Configure::Terminal::Property,
				"auto",
				"off",
				Configure::Terminal::Marker,
			)
			.expect("the module parses")
			.expect("the property is present"),
			Configure::Terminal::Property,
			"auto",
			"off",
			Configure::Terminal::Marker,
		)
		.expect("the module parses"),
		None
	);
}

/// A schema without the configured property returns `Ok(None)`.
#[test]
fn UnknownPropertyIsUnchanged() {
	assert_eq!(
		Configure::Terminal::Default(
			Schema,
			"terminal.integrated.other",
			"auto",
			"off",
			Configure::Terminal::Marker,
		)
		.expect("the module parses"),
		None
	);
}

/// A matching property with no `default` member returns `Ok(None)`.
#[test]
fn MissingDefaultIsUnchanged() {
	assert_eq!(
		Configure::Terminal::Default(
			"export const C = { 'terminal.integrated.gpuAcceleration': { \
			 type: 'string' } };\n",
			Configure::Terminal::Property,
			"auto",
			"off",
			Configure::Terminal::Marker,
		)
		.expect("the module parses"),
		None
	);
}
