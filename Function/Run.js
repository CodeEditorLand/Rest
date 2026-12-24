/**
 * Run.js - Execute the Rest compiler with the provided arguments.
 */
import { execSync } from "node:child_process";

import { existsSync } from "node:fs";

import { dirname, join } from "node:path";

import { fileURLToPath } from "node:url";

/** Directory of this leaf; the package root is one level up. */
const Here = dirname(fileURLToPath(import.meta.url));

/**
 * Execute the Rest compiler with the provided arguments
 * @param {...string} args - Command line arguments to pass to the Rest binary
 * @returns {Buffer} The output from the Rest compiler
 */
export default (...args) => {
	const binaryPath = join(
		Here,

		"..",

		"bin",

		process.platform === "win32" ? "Rest.exe" : "Rest",
	);

	if (!existsSync(binaryPath)) {
		throw new Error(
			`[Rest] Binary not found at: ${binaryPath}\n` +
				"[Rest] Please ensure the package is properly installed with: npm install",
		);
	}

	return execSync(`"${binaryPath}" ${args.map((a) => `"${a}"`).join(" ")}`, {
		encoding: "utf8",
	});
};
