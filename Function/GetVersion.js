/**
 * GetVersion.js - Get the version of the installed Rest compiler.
 */
import run from "./Run.js";

/**
 * Get the version of the installed Rest compiler
 * @returns {string} The version string
 */
export default () => {
	try {
		return run("--version").match(/v?\d+\.\d+\.\d+/)?.[0] || "unknown";
	} catch (_error) {
		return "unknown";
	}
};
