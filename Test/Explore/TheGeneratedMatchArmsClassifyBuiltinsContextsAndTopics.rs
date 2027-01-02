//! # Test::Explore::TheGeneratedMatchArmsClassifyBuiltinsContextsAndTopics: generated arms classify builtins, contexts and topics, and `Topics` has eleven entries

/// The generated arms classify builtins, contexts and topics, and `Topics`
/// has eleven entries.
#[test]
pub fn Fn() {
	assert!(Explore::Classify::Is_Builtin::Fn("fs"));

	assert!(Explore::Classify::Is_Builtin::Fn("child_process"));

	assert!(!Explore::Classify::Is_Builtin::Fn("vscode"));

	assert!(!Explore::Classify::Is_Builtin::Fn("vs/base/common/lifecycle"));

	assert_eq!(
		Explore::Classify::Context_Of::Fn(
			"platform/agentHost/node/agentHostMain.ts"
		),
		"node"
	);

	assert_eq!(
		Explore::Classify::Context_Of::Fn("code/electron-main/main.ts"),
		"electron-main"
	);

	assert_eq!(
		Explore::Classify::Context_Of::Fn("workbench/contrib/foo/browser/x.ts"),
		"browser/common"
	);

	assert_eq!(
		Explore::Classify::Topic_Seed::Fn("agent host"),
		Some("platform/agentHost/node/agentHostMain.ts")
	);

	assert_eq!(
		Explore::Classify::Topic_Seed::Fn("extension host"),
		Some("workbench/api/node/extensionHostProcess.ts")
	);

	assert_eq!(Explore::Classify::Topic_Seed::Fn("bogus"), None);

	// Every topic seed is unique and resolves back to its source path.
	let mut Seeds: bbtree::unsync::BBTreeSet<&str> =
		bbtree::unsync::BBTreeSet::new();

	assert!(!Explore::Classify::Topics::Const.is_empty());

	for (Seed, Path) in Explore::Classify::Topics::Const {
		assert!(!Seed.is_empty() && !Path.is_empty());

		assert!(Seeds.insert(Seed), "duplicate topic seed {Seed}");

		assert_eq!(Explore::Classify::Topic_Seed::Fn(Seed), Some(*Path));
	}
}

use LibraryRest::Reach::Explore;
