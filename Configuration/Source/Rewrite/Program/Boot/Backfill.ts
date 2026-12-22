// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Boot/Backfill.ts: fills the init-data fields the workbench assumes are non-null.
 *
 * @module Boot/Backfill
 *
 * ## Contract
 *
 * - Inserted before `setupNLS(configuration);` in `vs/code/electron-browser/workbench/workbench.js`, where the resolved `configuration` binding is in scope (mechanism: `Program.rs` `Boot_Steps` `Find::Call_Statement("setupNLS")`, `Place::Before`).
 * - `Fix(Profile)`: fills a missing `location` (`/User/profiles/<id or "default">`), `promptsHome` (`/User/prompts`), `extensionsResource` (`/User/extensions.json`), and `mcpResource` (`/User/mcp.json`), each with scheme `vscode-userdata`.
 * - `MUST` leave an existing truthy `colorScheme`/`externalTerminal`, an existing array `detectedProfiles`/`perfMarks`, and an existing string `backupPath` untouched (mechanism: `!field`, `Array.isArray` and `typeof` guards); defaults `colorScheme` to `{ dark: false, highContrast: false }`, `detectedProfiles`/`perfMarks` to `[]`, `externalTerminal` to `{ linux: {}, osx: {}, windows: {} }`, and coerces a non-undefined non-string `backupPath` to `""` while leaving `undefined` untouched so the workbench derives the `empty-window` workspace id (mechanism: `backupPath !== undefined` guard).
 *
 * ## Limits
 *
 * - Mutates `configuration` in place; it is a fragment, not a module, and depends on the free `configuration` binding and on `// @ts-nocheck`.
 * - `Fix` skips a falsy profile and does not validate existing field shapes.
 * - Only applies profile defaults when `configuration.profiles` is truthy.
 */

if (configuration.profiles) {

	/** URI scheme used for every default profile resource path. */
	const Scheme = "vscode-userdata";

	/** Fills missing resource fields on one profile object in place. */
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

if (
	configuration.backupPath !== undefined &&
	typeof configuration.backupPath !== "string"
) {

	configuration.backupPath = "";
}
