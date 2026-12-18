// @ts-nocheck
/**
 * BaseUrl - the workbench's base URL, rebased on the served application path.
 *
 * Replaces the compiled `new URL(`.../out/...`, import.meta.url)` expression in
 * `vs/code/electron-browser/workbench/workbench.js`. `__LAND_APPLICATION__` is
 * the placement's application path.
 */

new URL(location.origin + "__LAND_APPLICATION__")
