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

	assert_eq!(Explore::Classify::Topics::Const.len(), 11);
}

use LibraryRest::Reach::Explore;
