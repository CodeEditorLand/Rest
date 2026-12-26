//! # Reach::Explore::Classify::Topics: the process topics and their seed module

/// The process topics from the research notes and their seed module.
pub const Const:&[(&str, &str)] = &[
	("electron main", "code/electron-main/main.ts"),

	(
		"shared process",

		"code/electron-utility/sharedProcess/sharedProcessMain.ts",
	),

	("CLI process", "code/node/cliProcessMain.ts"),

	("server (web/remote)", "server/node/server.main.ts"),

	("extension host", "workbench/api/node/extensionHostProcess.ts"),

	("pty host", "platform/terminal/node/ptyHostMain.ts"),

	("file watcher", "platform/files/node/watcher/watcherMain.ts"),

	("agent host", "platform/agentHost/node/agentHostMain.ts"),

	("web workbench", "workbench/browser/web.main.ts"),

	("desktop workbench", "workbench/workbench.desktop.main.ts"),

	("sessions", "sessions/sessions.core.main.ts"),
];
