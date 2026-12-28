// @ts-nocheck
/**
 * # Rest/Configuration/Source/Rewrite/Static/Alias.ts: origin-root `/Static/*` requests under the Rest server root
 *
 * Compiled by `Configuration/Build.rs` `Scripts()` into
 * `OUT_DIR/Rewrite/Static/Alias.js` and appended by `Rewrite::Pass::Static`
 * to the compiled `vs/server/node/webClientServer.js`, so the server answers
 * the same origin-root `/Static/*` layout the bundled Sky/Tauri shell serves.
 *
 * ## Contract
 *
 * - `ResolveStaticPath(Pathname) -> string | undefined`: maps one request
 *   pathname beginning with `/Static/` to a path relative to the server's
 *   `APP_ROOT` (the directory containing `out/`, `extensions/` and
 *   `node_modules/`), or `undefined` for every other pathname.
 * - Maps `/Static/Application/vs/*` to `/out/vs/*`, the other
 *   `/Static/Application/{extensions,node_modules,node_modules.asar,resources}/*`
 *   trees and the root `product.json`/`package.json`/`extensions.manifest.json`
 *   files to their tree-relative paths, and any other
 *   `/Static/Application/*` to `/out/*` (the Maintain `Serve.mjs` contract).
 * - Maps the workbench stylesheet URL (both the upstream
 *   `/static/out/vs/code/browser/workbench/workbench.css` request and the
 *   origin-root `/Static/Application/vs/code/browser/workbench/workbench.css`
 *   alias) to `/workbench.css`: `Server::Stylesheet` generates the bundle
 *   beside the compiled tree, not inside `out`, so browser unit tests that
 *   preload every `.css` module under `out` do not load it as a duplicate
 *   product stylesheet.
 * - Maps `/Static/extensions/*`, `/Static/node_modules/*`,
 *   `/Static/node_modules.asar/*` to the same tree-relative trees and
 *   `/Static/extensions.manifest.json` to the tree manifest.
 *
 * ## Limits
 *
 * - Pure pathname mapping: it does not decode escapes, strip a query, read the
 *   file or enforce the root boundary; `_handleStatic` in `webClientServer.js`
 *   owns decoding and `isEqualOrParent` containment.
 * - Only `/Static/` paths and the one workbench stylesheet URL are mapped;
 *   every other upstream `/static/*` path and the product prefixed
 *   `/oss-dev/static/*` routes stay with the upstream handler.
 */

/** Resolve one origin-root `/Static/*` pathname to an APP_ROOT-relative path. */
export const ResolveStaticPath = (Pathname) => {
	if (typeof Pathname !== "string") {
		return undefined;
	}

	const Workbench = "vs/code/browser/workbench/workbench.css";

	if (Pathname === `/static/out/${Workbench}`) {
		return "/workbench.css";
	}

	if (!Pathname.startsWith("/Static/")) {
		return undefined;
	}

	const Rest = Pathname.slice("/Static/".length);

	if (Rest === "extensions.manifest.json") {
		return "/extensions.manifest.json";
	}

	if (Rest === "product.json") {
		return "/product.json";
	}

	if (
		Rest.startsWith("extensions/") ||
		Rest.startsWith("node_modules/") ||
		Rest.startsWith("node_modules.asar/")
	) {
		return `/${Rest}`;
	}

	if (!Rest.startsWith("Application/")) {
		return undefined;
	}

	const Application = Rest.slice("Application/".length);

	if (Application === Workbench) {
		return "/workbench.css";
	}

	if (Application.startsWith("vs/")) {
		return `/out/${Application}`;
	}

	if (
		Application.startsWith("extensions/") ||
		Application.startsWith("node_modules/") ||
		Application.startsWith("node_modules.asar/") ||
		Application.startsWith("resources/") ||
		Application === "product.json" ||
		Application === "package.json" ||
		Application === "extensions.manifest.json"
	) {
		return `/${Application}`;
	}

	return `/out/${Application}`;
};
