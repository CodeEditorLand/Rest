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
 *   list the dev path produces. Only rows carrying a `Land.ExtensionManifest/1`
 *   `normalized` typed row are consumed; a raw `manifest` value is never read.
 * - Resolves the extension root by trying, in order: the explicit
 *   `globalThis.__LAND_BUILTIN_EXTENSIONS_ROOT__` (an absolute URL or path
 *   whose `extensions.manifest.json` and `extensions/` children are the
 *   shipped rows), `/Static` (the bundled shell layout, where
 *   `Maintain` materializes `Static/extensions.manifest.json` and
 *   `Static/extensions/`), then the upstream `builtinExtensionsPath`
 *   convention (`FileAccess.asBrowserUri(builtinExtensionsPath)/..`). A
 *   candidate is accepted only when its `extensions.manifest.json` responds
 *   with a JSON object carrying an `extensions` array, so a host that answers
 *   a missing path with its SPA `index.html` falls through to the next root.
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
				const Origin =
					typeof location === "object" && location
						? location.origin
						: "";

				const Fallback = URI.joinPath(
					FileAccess.asBrowserUri(builtinExtensionsPath),

					"..",
				);

				const Candidates = [];

				if (globalThis.__LAND_BUILTIN_EXTENSIONS_ROOT__) {
					Candidates.push(
						URI.parse(
							String(globalThis.__LAND_BUILTIN_EXTENSIONS_ROOT__),
						),
					);
				}

				// The bundled shell serves the Rest tree at `/Static` and
				// materializes the manifest beside `extensions/` there.
				Candidates.push(URI.parse(`${Origin}/Static`));

				Candidates.push(Fallback);

				let data = globalThis.__LAND_BUILTIN_EXTENSIONS__;

				let appRoot = globalThis.__LAND_BUILTIN_EXTENSIONS_ROOT__
					? Candidates[0]
					: Fallback;

				if (!data) {
					for (const Candidate of Candidates) {
						try {
							const Response = await fetch(
								URI.joinPath(
									Candidate,

									"extensions.manifest.json",
								).toString(true),
							);

							if (!Response.ok) continue;

							const Parsed = await Response.json();

							if (Parsed && Array.isArray(Parsed.extensions)) {
								data = Parsed;

								appRoot = Candidate;

								break;
							}
						} catch {
							/* not this root: try the next candidate */
						}
					}
				}

				if (!data) {
					throw new Error(
						"builtin extensions manifest not found under any known root",
					);
				}

				const rows = (
					data && data.extensions ? data.extensions : []
				).filter(
					(row) =>
						row &&
						row.normalized &&
						row.normalized.schema === "Land.ExtensionManifest/1",
				);

				this.builtinExtensionsPromises = rows.map(async (row) => {
					const Normalized = row.normalized;

					const {
						schema: _Schema,
						identifier: _Identifier,
						contributionRows: _ContributionRows,
						declaredActivationEvents,
						implicitActivationEvents: _ImplicitActivationEvents,
						activationEvents,
						...ManifestFields
					} = Normalized;

					return {
						identifier: { id: row.id },
						isBuiltin: true,
						isValid: true,
						location: URI.joinPath(appRoot, row.path),
						manifest: {
							...ManifestFields,
							activationEvents: Array.isArray(
								declaredActivationEvents,
							)

								? declaredActivationEvents
								: Array.isArray(activationEvents)

									? activationEvents
									: [],
						},
						preRelease: false,
						targetPlatform: TargetPlatform.WEB,
						type: ExtensionType.System,
						validations: [],
					};
				});
			} catch (error) {
				this.logService.error(error);
			}
		}

		return [...(await Promise.all(this.builtinExtensionsPromises))];
	}
}
