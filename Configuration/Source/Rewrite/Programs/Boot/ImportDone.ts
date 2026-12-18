// @ts-nocheck
/**
 * ImportDone - the mark after the workbench module import.
 *
 * Inserted after `const result = await import(workbenchUrl);`.
 */

performance.mark("land:wb:importDone");
