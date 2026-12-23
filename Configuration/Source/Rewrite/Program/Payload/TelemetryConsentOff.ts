// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Program/Payload/TelemetryConsentOff.ts: pre-bakes `telemetry.telemetryLevel: off` and ~28 related settings into `localStorage` and `__LAND_PREBAKED_CONFIG__` so TelemetryService starts disabled.
 *
 * @module Payload/TelemetryConsentOff
 *
 * ## Contract
 *
 * - Prepended to both workbench entry modules (`vs/code/browser/workbench/workbench.js`
 *   and `vs/code/electron-browser/workbench/workbench.js`) by `Rewrite::Payload`
 *   with marker `__LAND_TELEMETRY_CONSENT_OFF__`.
 * - Pre-bakes `telemetry.telemetryLevel: off` and ~28 related settings into `localStorage` and `__LAND_PREBAKED_CONFIG__` so TelemetryService starts disabled.
 * - Idempotent at runtime through its own window flag; the build-time marker
 *   guards a second injection.
 *
 * ## Limits
 *
 * - Fragment, not a module: runs at module evaluation before the workbench
 *   boot and depends on the DOM globals it names and on `// @ts-nocheck`.
 * - Swallows its own failures; nothing is logged when the host globals are absent.
 */

(() => {
	type PrebakeKey =
		| "telemetry.telemetryLevel"
		| "telemetry.feedback.enabled"
		| "workbench.enableExperiments"
		| "workbench.settings.enableNaturalLanguageSearch"
		| "workbench.welcomePage.walkthroughs.openOnInstall"
		| "workbench.startupEditor"
		| "workbench.enableSearchEditorPreview"
		| "workbench.tips.enabled"
		| "workbench.welcomeBanner.enabled"
		| "update.mode"
		| "update.showReleaseNotes"
		| "update.enableWindowsBackgroundUpdates"
		| "extensions.autoUpdate"
		| "extensions.autoCheckUpdates"
		| "extensions.ignoreRecommendations"
		| "extensions.showRecommendationsOnlyOnDemand"
		| "extensions.closeExtensionDetailsOnViewChange"
		| "extensions.experimental.deferredStartupFinishedActivation"
		| "redhat.telemetry.enabled"
		| "chat.experimental.detectParticipant.enabled"
		| "chat.experimental.offerSetup"
		| "security.workspace.trust.banner"
		| "security.workspace.trust.startupPrompt"
		| "security.workspace.trust.untrustedFiles"
		| "security.workspace.trust.enabled"
		| "workbench.cloudChanges.autoStore"
		| "workbench.cloudChanges.continueOn"
		| "settingsSync.keybindingsPerPlatform"
		| "workbench.experimental.share.enabled";

	((): void => {
		if (typeof window === "undefined") return;

		const Marker = "__LAND_TELEMETRY_CONSENT_OFF__";

		const Land = window as unknown as Record<string, unknown>;

		if (Land[Marker]) return;

		Land[Marker] = true;

		const Prebake: Record<PrebakeKey, string | boolean> = {
			"chat.experimental.detectParticipant.enabled": false,

			"chat.experimental.offerSetup": false,

			"extensions.autoCheckUpdates": false,

			"extensions.autoUpdate": false,

			"extensions.closeExtensionDetailsOnViewChange": true,

			"extensions.experimental.deferredStartupFinishedActivation": false,

			"extensions.ignoreRecommendations": true,

			"extensions.showRecommendationsOnlyOnDemand": true,

			"redhat.telemetry.enabled": false,

			"security.workspace.trust.banner": "never",

			"security.workspace.trust.enabled": false,

			"security.workspace.trust.startupPrompt": "never",

			"security.workspace.trust.untrustedFiles": "open",

			"settingsSync.keybindingsPerPlatform": false,

			"telemetry.feedback.enabled": false,

			"telemetry.telemetryLevel": "off",

			"update.enableWindowsBackgroundUpdates": false,

			"update.mode": "none",

			"update.showReleaseNotes": false,

			"workbench.cloudChanges.autoStore": "off",

			"workbench.cloudChanges.continueOn": "off",

			"workbench.enableExperiments": false,

			"workbench.enableSearchEditorPreview": false,

			"workbench.experimental.share.enabled": false,

			"workbench.settings.enableNaturalLanguageSearch": false,

			"workbench.startupEditor": "none",

			"workbench.tips.enabled": false,

			"workbench.welcomeBanner.enabled": false,

			"workbench.welcomePage.walkthroughs.openOnInstall": false,
		};

		Land["__LAND_PREBAKED_CONFIG__"] = Prebake;

		((): void => {
			try {
				for (const Key of Object.keys(Prebake) as Array<PrebakeKey>) {
					const Value = JSON.stringify(Prebake[Key]);

					try {
						localStorage.setItem(
							`settings.application.${Key}`,

							Value,
						);
					} catch {
						/* ignore quota / private mode */
					}

					try {
						localStorage.setItem(
							`workbench.settings.${Key}`,

							Value,
						);
					} catch {
						/* ignore quota / private mode */
					}
				}

				localStorage.setItem("workbench.telemetry.optOut", "1");

				localStorage.setItem("vscode.telemetry.optOut", "1");
			} catch {
				/* ignore */
			}
		})();

		Land["__LAND_TELEMETRY_ENABLED__"] = false;

		try {
			const Host = (globalThis as any).__LAND_HOST__;

			const Invoke =
				Host && typeof Host.Invoke === "function"
					? Host.Invoke
					: (globalThis as any).__LAND_HOST_INVOKE__;

			if (typeof Invoke === "function") {
				Invoke("MountainIPCInvoke", {
					method: "diagnostic:log",
					params: [
						"cel-polyfill",
						`[LandFix:Telemetry] consent prebaked off; ${Object.keys(Prebake).length} keys seeded`,
					],
				}).catch(() => {});
			}
		} catch {}
	})();
})();
