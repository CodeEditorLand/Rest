// @ts-nocheck
/**
 * Catch - swallow the lazy output-folder rejection.
 *
 * Appended after the promise shape in
 * `workbench/contrib/output/browser/outputServices.js`; the leading
 * `__LAND_ANCHOR__` placeholder is dropped when the payload is rendered.
 */

__LAND_ANCHOR__.catch(() => __LAND_UNDEFINED__)
