//! # Test::PromptLocations: the upstream prompt folders reflected with origins
//!
//! ## Contract
//!
//! - `Fact::PromptLocations::Fn(<Text>, <Program>, <Relative>)` over the pinned
//!   `promptFileLocations.ts` returns the folder constants and the `DEFAULT_*`
//!   array rows, each with its `Origin` (`<file>:<line>`).
//! - `MUST` resolve `export const` declarations (not only bare `const`),
//!   constant identifiers and `'~/' + CONST` concatenation.
//!
//! ## Limits
//!
//! - Reads the pinned upstream file only; asserts representative rows, not the
//!   full table.
//!
//! Because: the collector once returned an empty table because every
//! declaration in the upstream file is exported; this test pins the resolution.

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

use std::path::PathBuf;

use LibraryRest::Fact::PromptLocations;

/// Reflect the pinned upstream file and assert its agent and hook rows.
#[test]
fn UpstreamPromptFoldersAreReflected() {
	let Path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src/vs/workbench/contrib/chat/common/promptSyntax/config/promptFileLocations.ts",
	);

	let Text = std::fs::read_to_string(&Path)
		.expect("the upstream prompt-location file is readable");

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn(
		&Allocator,
		&Text,
		oxc_span::SourceType::ts(),
	);

	assert!(Parsed.diagnostics.is_empty(), "the upstream file parses");

	let Rows = PromptLocations::Fn(
		&Text,
		&Parsed.program,
		"vs/workbench/contrib/chat/common/promptSyntax/config/promptFileLocations.ts",
	);

	assert!(Rows.len() >= 20, "the whole table is reflected: {}", Rows.len());

	assert!(
		Rows.iter().all(|Each| !Each.Origin.is_empty()),
		"every row carries its upstream origin"
	);

	let ClaudeAgents = Rows
		.iter()
		.find(|Each| {
			Each.Family == "DEFAULT_AGENT_SOURCE_FOLDERS"
				&& Each.Path == "~/.claude/agents"
		})
		.expect("the personal claude agents row is reflected");

	assert_eq!(ClaudeAgents.Source, "ClaudePersonal");

	assert_eq!(ClaudeAgents.Storage, "user");

	assert!(
		ClaudeAgents.Origin.ends_with("promptFileLocations.ts:205"),
		"the origin points at the declaring line: {}",
		ClaudeAgents.Origin
	);

	assert!(
		Rows.iter().any(|Each| {
			Each.Family == "DEFAULT_AGENT_SOURCE_FOLDERS"
				&& Each.Path == "~/.copilot/agents"
		}),
		"the personal copilot agents row is reflected"
	);

	assert!(
		Rows.iter()
			.any(|Each| { Each.Family == "Folder" && Each.Path == ".claude" }),
		"the folder constant is reflected"
	);

	assert!(
		Rows.iter().any(|Each| Each.Path == ".claude/settings.json"),
		"the hook file row is reflected"
	);
}
