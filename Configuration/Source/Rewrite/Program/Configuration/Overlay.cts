// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Programs/Configuration/Overlay.ts: `IConfigurationService.getValue` overlay read.
 *
 * @module Configuration/Overlay
 *
 * ## Contract
 *
 * - Inserted at the start of `getValue(arg1, arg2)` in
 *   `platform/configuration/common/configurationService.js` and
 *   `workbench/services/configuration/browser/configurationService.js` by
 *   `Programs.rs` `Configuration_Steps` (`Find::Method("getValue")`,
 *   `Place::Before`), where `arg1` is in scope.
 * - When `globalThis.__CEL_OVERRIDE_CONFIG__` holds a string key `arg1`,
 *   returns that value instead of consulting the configuration layers.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the free `arg1` binding and on
 *   `// @ts-nocheck`.
 * - Non-string `arg1` (the `IConfigurationOverrides`-only call shape) falls
 *   through to upstream.
 */

{
	const __CEL_O = (globalThis as any).__CEL_OVERRIDE_CONFIG__;

	if (
		__CEL_O &&
		typeof arg1 === "string" &&
		Object.prototype.hasOwnProperty.call(__CEL_O, arg1)
	) {
		return __CEL_O[arg1];
	}
}
