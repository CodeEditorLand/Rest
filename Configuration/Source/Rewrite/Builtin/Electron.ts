// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Builtin/Electron.ts: the manifest fallback for `Rewrite::Builtin`'s electron scanner.
 *
 * @module Builtin/Electron
 *
 * ## Contract
 *
 * - Compiled by `Build.rs` `Rewrite()` into
 *   `OUT_DIR/Rewrite/Builtin/Electron.js`; `Builtin.rs` includes that output
 *   and splits it at the `LAND_BUILTIN_EXTENSIONS_MANIFEST_ELECTRON` marker:
 *   the import lines land after the module's `URI` import anchor and the
 *   wrapper lands at the module tail.
 * - The wrapper replaces
 *   `ExtensionsScannerService.prototype.scanSystemExtensions` with a manifest
 *   fallback when the file-system scan yields nothing (or only non-`file:`
 *   rows), mapping only `Land.ExtensionManifest/1` `normalized` rows to the
 *   same `IScannedBuiltinExtension` shape the dev path builds; a raw
 *   `manifest` value is never read.
 * - Appended after the module body: the wrapper touches
 *   `ExtensionsScannerService.prototype` and a top-level `let` binding is in
 *   the temporal dead zone until its declaration runs, so prepending it
 *   before the class definition throws at module evaluation and the scanner
 *   singleton never registers.
 * - Carries the `LAND_BUILTIN_EXTENSIONS_MANIFEST_ELECTRON` marker comment
 *   `Rewrite::Builtin` checks for idempotence.
 *
 * ## Limits
 *
 * - Fragment, not a module: depends on the target module's
 *   `ExtensionsScannerService`, `URI`, `FileAccess`, `builtinExtensionsPath`,
 *   `ExtensionType` and `TargetPlatform` bindings, hence `// @ts-nocheck`.
 * - The fallback rows carry a `file:` location built from the on-disk builtin
 *   extensions root Mountain reports in `configuration.builtinExtensionsPath`
 *   (read through `environmentService.configuration`; `environmentService`
 *   `builtinExtensionsPath` is a virtual `/Static/extensions` path in the
 *   webview). A POSIX absolute path, a Windows drive path and a UNC path all
 *   root the rows at that real directory; a Windows verbatim `\\?\` prefix is
 *   stripped first because `URI.file` would otherwise keep `%3F` as the
 *   authority. A virtual `/Static...` value still falls back to
 *   `systemExtensionsLocation`. VS Code's
 *   `ExtensionManagementServerService.getExtensionManagementServer` accepts
 *   only `file:`/`vscodeRemote:` schemes and throws `Invalid Extension` for an
 *   `http:` location, which aborts `_resolveAndProcessExtensions` before any
 *   language/grammar extension point is handled.
 * - The original scan result is kept only when every entry has a `file:`
 *   location: in the live dev tree `/Static/extensions` is served over HTTP, so
 *   the base scanner returns rows with `http:` locations and must fall through
 *   to the manifest rows (which carry on-disk `file:` locations).
 */

import {
	builtinExtensionsPath,
	FileAccess,
} from "../../../../base/common/network.js";

import {
	ExtensionType,
	TargetPlatform,
} from "../../../../platform/extensions/common/extensions.js";

/*! LAND_BUILTIN_EXTENSIONS_MANIFEST_ELECTRON */
const __LandScanSystemExtensions =
	ExtensionsScannerService.prototype.scanSystemExtensions;

ExtensionsScannerService.prototype.scanSystemExtensions = async function (
	scanOptions,
) {

	let scanned = [];

	try {
		scanned = await __LandScanSystemExtensions.call(this, scanOptions);
	} catch (error) {
		this.logService.error(error);
	}

	if (
		scanned &&
		scanned.length &&
		scanned.every(
			(entry) =>
				entry && entry.location && entry.location.scheme === "file",
		)
	) {
		return scanned;
	}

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

		const rows = (data && data.extensions ? data.extensions : []).filter(
			(row) =>
				row &&
				row.normalized &&
				row.normalized.schema === "Land.ExtensionManifest/1",
		);

		const Config =
			this.environmentService && this.environmentService.configuration;

		// `environmentService.builtinExtensionsPath` is the webview's virtual
		// `/Static/extensions`, so a manifest row's `location` has to be rooted
		// at the real on-disk directory the host reported in
		// `configuration.builtinExtensionsPath`. That value is a POSIX path on
		// Unix and a Windows drive or UNC path (often with the `\\?\` verbatim
		// prefix) on Windows; only a virtual `/Static...` value falls back to
		// `systemExtensionsLocation`. `URI.file` keeps a verbatim prefix as a
		// `%3F` authority, so strip it before building the URI.
		const DiskPath = (
			Config && typeof Config.builtinExtensionsPath === "string"
				? Config.builtinExtensionsPath
				: ""
		).replace(/^\\\\\?\\/, "");

		const IsVirtual =
			DiskPath === "/Static" ||
			DiskPath.indexOf("/Static/") === 0 ||
			DiskPath.indexOf("\\Static\\") === 0 ||
			DiskPath.indexOf("/Static\\") === 0;

		const IsAbsolute =
			DiskPath.charAt(0) === "/" ||
			/^[A-Za-z]:[\\/]/.test(DiskPath) ||
			DiskPath.indexOf("\\\\") === 0;

		const diskRoot =
			DiskPath && !IsVirtual && IsAbsolute
				? URI.joinPath(URI.file(DiskPath), "..")

				: URI.joinPath(
						this.systemExtensionsLocation ||
							FileAccess.asBrowserUri(builtinExtensionsPath),

						"..",
					);

		return rows.map((row) => {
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
				location: URI.joinPath(diskRoot, row.path),
				manifest: {
					...ManifestFields,
					activationEvents: Array.isArray(declaredActivationEvents)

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

		return scanned || [];
	}
};
