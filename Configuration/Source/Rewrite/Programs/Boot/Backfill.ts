// @ts-nocheck
/**
 * Backfill - the init-data fields the workbench assumes are non-null.
 *
 * Inserted before `setupNLS(configuration);`, where the resolved
 * `configuration` binding is in scope.
 */

if (configuration.profiles) {

	const Scheme = "vscode-userdata";

	const Fix = (Profile: any) => {
		if (!Profile) return;

		if (!Profile.location) {
			Profile.location = {
				path: "/User/profiles/" + (Profile.id || "default"),

				scheme: Scheme,
			};
		}

		if (!Profile.promptsHome) {
			Profile.promptsHome = { path: "/User/prompts", scheme: Scheme };
		}

		if (!Profile.extensionsResource) {
			Profile.extensionsResource = {
				path: "/User/extensions.json",

				scheme: Scheme,
			};
		}

		if (!Profile.mcpResource) {
			Profile.mcpResource = {
				path: "/User/mcp.json",

				scheme: Scheme,
			};
		}
	};

	Fix(configuration.profiles.profile);

	if (Array.isArray(configuration.profiles.all)) {
		configuration.profiles.all.forEach(Fix);
	}
}

if (!configuration.colorScheme) {

	configuration.colorScheme = { dark: false, highContrast: false };
}

if (!Array.isArray(configuration.detectedProfiles)) {

	configuration.detectedProfiles = [];
}

if (!configuration.externalTerminal) {

	configuration.externalTerminal = { linux: {}, osx: {}, windows: {} };
}

if (!Array.isArray(configuration.perfMarks)) {

	configuration.perfMarks = [];
}

if (typeof configuration.backupPath !== "string") {

	configuration.backupPath = "";
}
