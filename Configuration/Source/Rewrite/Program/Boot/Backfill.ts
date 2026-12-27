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
 * - When `configuration.product` exists without an `extensionsGallery`, fills
 *   the Open VSX gallery object (`serviceUrl` `https://open-vsx.org/api`,
 *   `itemUrl` `https://open-vsx.org/extension/{publisher}/{name}` and
 *   `resourceUrlTemplate`
 *   `https://open-vsx.org/api/{publisher}/{name}/{version}/file/{path}`) so
 *   the workbench's `ExtensionGalleryManifestService` reports the gallery as
 *   available (`extensions.hasGallery`) and the Mountain-backed gallery
 *   substitute is enabled. An existing `extensionsGallery` is left untouched.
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

// The workbench product service gates the extension marketplace on
// `product.extensionsGallery.serviceUrl`: without it
// `ExtensionGalleryManifestService.extensionGalleryManifestStatus` stays
// `Unavailable`, the `extensions.hasGallery` context key is false, and the
// Extensions view hides marketplace search/install even though Mountain's
// Open VSX client and the Rest gallery substitute serve those routes. Seed
// the Open VSX gallery object the shipped product may omit; a configured
// gallery always wins.
if (configuration.product && !configuration.product.extensionsGallery) {
	configuration.product.extensionsGallery = {
		itemUrl: "https://open-vsx.org/extension/{publisher}/{name}",

		resourceUrlTemplate:
			"https://open-vsx.org/api/{publisher}/{name}/{version}/file/{path}",

		serviceUrl: "https://open-vsx.org/api",
	};
}
