//! # Test::PromptLocations::UpstreamPromptFoldersAreReflected: reflect the pinned upstream file and assert its agent and hook rows

/// Reflect the pinned upstream file and assert its agent and hook rows.
#[test]
pub fn Fn() {
	let Path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(
		"../../Dependency/Microsoft/Dependency/Editor/src/vs/workbench/contrib/chat/common/promptSyntax/config/promptFileLocations.ts",
	);

	let Text = std::fs::read_to_string(&Path)
		.expect("the upstream prompt-location file is readable");

	let Allocator = oxc_allocator::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::Fn::Fn(
		&Allocator,
		&Text,
		oxc_span::SourceType::ts(),
	);

	assert!(Parsed.diagnostics.is_empty(), "the upstream file parses");

	let Rows = PromptLocations::Fn::Fn(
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

	assert_eq!(
		ClaudeAgents.Origin,
		format!(
			"vs/workbench/contrib/chat/common/promptSyntax/config/promptFileLocations.ts#DEFAULT_AGENT_SOURCE_FOLDERS.{}",
			ClaudeAgents.Name
		),
		"the origin names the declaring file and row identity: {}",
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

use std::path::PathBuf;

use LibraryRest::Fact::Upstream::PromptLocations;
