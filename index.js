#!/usr/bin/env node
/**
 * index.js - Main entry point for @codeeditorland/rest NPM package
 *
 * This file provides the main module export for the Rest compiler.
 * It re-exports the CLI wrapper functionality.
 *
 * Leaves live under `Function/`: `Run.js` executes the binary and
 * `GetVersion.js` reads its version. This file is the package barrel: it
 * re-exports both by name and keeps the default `{ getVersion, run }` surface.
 */
import run from "./Function/Run.js";

import getVersion from "./Function/GetVersion.js";

export { run, getVersion };

// Export CLI functionality for programmatic use
export default {
	getVersion,

	run,
};
