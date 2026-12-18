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
				scheme: Scheme,

				path: "/User/profiles/" + (Profile.id || "default"),
			};
		}

		if (!Profile.promptsHome) {
			Profile.promptsHome = { scheme: Scheme, path: "/User/prompts" };
		}

		if (!Profile.extensionsResource) {
			Profile.extensionsResource = {
				scheme: Scheme,

				path: "/User/extensions.json",
			};
		}

		if (!Profile.mcpResource) {
			Profile.mcpResource = {
				scheme: Scheme,

				path: "/User/mcp.json",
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

	configuration.externalTerminal = { windows: {}, osx: {}, linux: {} };
}

if (!Array.isArray(configuration.perfMarks)) {

	configuration.perfMarks = [];
}

if (typeof configuration.backupPath !== "string") {

	configuration.backupPath = "";
}
