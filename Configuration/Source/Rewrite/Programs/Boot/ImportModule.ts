// @ts-nocheck
/**
 * ImportModule - the mark before the workbench module import.
 *
 * Inserted before `const result = await import(workbenchUrl);`.
 */

performance.mark("land:wb:importModule");
