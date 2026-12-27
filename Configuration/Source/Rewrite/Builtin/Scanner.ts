// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Builtin/Scanner.ts: the manifest-backed `scanBuiltinExtensions` method for `Rewrite::Builtin`.
 *
 * @module Builtin/Scanner
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Rewrite()` into
 *   `OUT_DIR/Rewrite/Builtin/Scanner.js`; `Builtin.rs` includes that output
 *   and locates the `async scanBuiltinExtensions()` method as an OXC
 *   `MethodDefinition` span.
 * - `Rewrite::Builtin::Files` splices the extracted method into
 *   `vs/workbench/services/extensionManagement/browser/builtinExtensionsScannerService.js`,
 *   replacing the upstream `scanBuiltinExtensions` method.
 * - When the constructor found no builtin extensions, loads the shipped
 *   `extensions.manifest.json` rows and builds the `IScannedBuiltinExtension`
 *   list the dev path produces.
 * - Carries the `LAND_BUILTIN_EXTENSIONS_MANIFEST` marker comment
 *   `Rewrite::Builtin` checks for idempotence.
 *
 * ## Limits
 *
 * - Fragment, not a module: the class wrapper exists only so a parser accepts
 *   a method declaration; only the method text is spliced, never the class.
 * - Depends on the target module's `this`, `URI`, `FileAccess`,
 *   `builtinExtensionsPath`, `ExtensionType` and `TargetPlatform` bindings,
 *   hence `// @ts-nocheck`.
 */

class BuiltinScanner {
	async scanBuiltinExtensions() {
		/*! LAND_BUILTIN_EXTENSIONS_MANIFEST */
		if (this.builtinExtensionsPromises.length === 0) {
			try {
				const data =
					globalThis.__LAND_BUILTIN_EXTENSIONS__ ??
					(await (
						await fetch(
							FileAccess.asBrowserUri(
								"vs/../../extensions.manifest.json",
							).toString(true),
						)
					).json());

				const rows = data && data.extensions ? data.extensions : [];

				const appRoot = URI.joinPath(
					FileAccess.asBrowserUri(builtinExtensionsPath),

					"..",
				);

				this.builtinExtensionsPromises = rows.map(async (row) => ({
					identifier: { id: row.id },
					isBuiltin: true,
					isValid: true,
					location: URI.joinPath(appRoot, row.path),
					manifest: row.manifest,
					preRelease: false,
					targetPlatform: TargetPlatform.WEB,
					type: ExtensionType.System,
					validations: [],
				}));
			} catch (error) {
				this.logService.error(error);
			}
		}

		return [...(await Promise.all(this.builtinExtensionsPromises))];
	}
}
