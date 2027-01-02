/**
 * # Element/Rest/Configuration/Test/substitute-provider-parity.test.mjs
 *
 * Behavioural self-test for the Rest substitute providers that replace
 * upstream modules in the compiled tree:
 *
 * - `Substitute/Provider/ExtensionGalleryService.ts` installed as
 *   `vs/platform/extensionManagement/common/CELGalleryService.js` over the
 *   copied upstream `CELNativeExtensionGalleryService.js`.
 * - `Substitute/Provider/TelemetryService.ts` installed as
 *   `vs/platform/telemetry/common/CELTelemetryService.js` over the copied
 *   upstream `CELNativeTelemetryService.js`.
 *
 * The templates are compiled by Rest's build into OUT_DIR before the install
 * pass places them. This test materialises the authored template text against
 * an already compiled `out/vs` tree (by default the Rest staging output) and
 * asserts both halves of the contract:
 *
 * 1. Without the Land host invoke (browser unit tests, Node CLI), every
 *    overridden method delegates to the upstream implementation, so upstream
 *    tests observe the upstream request/appender/error behaviour.
 * 2. With the Land host invoke installed (the workbench runtime), the
 *    Mountain-backed paths stay in use.
 *
 * Run with:
 *   node --test Element/Rest/Configuration/Test/substitute-provider-parity.test.mjs
 * Override the compiled tree with `LAND_UPSTREAM_OUT_VS=<.../out/vs>`.
 */

import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { after, test } from "node:test";
import { pathToFileURL } from "node:url";

const REPO_ROOT = path.resolve(import.meta.dirname, "../../../..");
const PROVIDER_DIRECTORY = path.join(
	REPO_ROOT,
	"Element/Rest/Configuration/Source/Substitute/Provider",
);
const OUT_VS =
	process.env.LAND_UPSTREAM_OUT_VS ??
	path.join(REPO_ROOT, "Element/Rest/Target/Microsoft/VSCode/out/vs");
const NATIVE_GALLERY = path.join(
	OUT_VS,
	"platform/extensionManagement/common/CELNativeExtensionGalleryService.js",
);
const NATIVE_TELEMETRY = path.join(
	OUT_VS,
	"platform/telemetry/common/CELNativeTelemetryService.js",
);
const TELEMETRY_ENUM = path.join(
	OUT_VS,
	"platform/telemetry/common/telemetry.js",
);
const HAVE_COMPILED_TREE =
	fs.existsSync(NATIVE_GALLERY) &&
	fs.existsSync(NATIVE_TELEMETRY) &&
	fs.existsSync(TELEMETRY_ENUM);

const TEMPORARY_DIRECTORY = fs.mkdtempSync(
	path.join(os.tmpdir(), "land-substitute-parity-"),
);
after(() => {
	fs.rmSync(TEMPORARY_DIRECTORY, { force: true, recursive: true });
});

/**
 * Copy one authored provider template and its decomposed leaf folder into the
 * temporary directory, rewriting only imports that point outside the provider
 * source tree to absolute file URLs in the compiled tree.
 */
function materializeProvider(templateName, modulePath) {
	const relative = modulePath.replace(/\\/g, "/");
	const templateSource = path.join(PROVIDER_DIRECTORY, templateName);
	const templateRoot = templateSource.replace(/\.ts$/, "");

	const materializeFile = (sourceFile, destinationRelative) => {
		const destination = destinationRelative.replace(/\\/g, "/");
		const directory = path.posix.dirname(destination);
		let source = fs.readFileSync(sourceFile, "utf8");
		// Rest's TypeScript build strips this one type assertion before install.
		source = source.replace(/\(globalThis as any\)/g, "globalThis");
		source = source.replace(
			/(\bfrom\s+|\bimport\s+)(["'])(\.\.?\/[^"']+)\2/g,
			(_match, prefix, quote, specifier) => {
				const local = path.resolve(path.dirname(sourceFile), specifier);
				const localSource = local.endsWith(".js")
					? local.replace(/\.js$/, ".ts")
					: local;
				if (
					localSource.startsWith(`${PROVIDER_DIRECTORY}${path.sep}`) &&
					fs.existsSync(localSource)
				) {
					return _match;
				}
				const insideOutput = path.posix
					.normalize(path.posix.join(directory, specifier))
					.replace(/^vs\//, "");
				return `${prefix}${quote}${pathToFileURL(path.join(OUT_VS, insideOutput)).href}${quote}`;
			},
		);
		const target = path.join(TEMPORARY_DIRECTORY, destination);
		fs.mkdirSync(path.dirname(target), { recursive: true });
		fs.writeFileSync(target, source);
	};

	materializeFile(templateSource, relative);

	if (fs.existsSync(templateRoot) && fs.statSync(templateRoot).isDirectory()) {
		const leafFolder = path.basename(templateRoot);
		const entryDirectory = path.posix.dirname(relative);
		const walk = (directory) => {
			for (const entry of fs.readdirSync(directory, { withFileTypes: true })) {
				const absolute = path.join(directory, entry.name);
				if (entry.isDirectory()) {
					walk(absolute);
					continue;
				}
				if (!entry.name.endsWith(".ts")) continue;
				const inside = path
					.relative(templateRoot, absolute)
					.replace(/\\/g, "/")
					.replace(/\.ts$/, ".js");
				materializeFile(
					absolute,
					path.posix.join(entryDirectory, leafFolder, inside),
				);
			}
		};
		walk(templateRoot);
	}

	return pathToFileURL(
		path.join(TEMPORARY_DIRECTORY, relative),
	).href;
}

function withoutHost() {
	delete globalThis.__LAND_HOST__;
	delete globalThis.__LAND_HOST_INVOKE__;
}

test(
	"Extension Gallery delegates to upstream when no Land host invoke is installed",
	{ skip: !HAVE_COMPILED_TREE },
	async () => {
		withoutHost();
		const provider = await import(
			materializeProvider(
				"ExtensionGalleryService.ts",
				"vs/platform/extensionManagement/common/CELGalleryService.js",
			)
		);
		const prototype = (await import(pathToFileURL(NATIVE_GALLERY).href))
			.AbstractExtensionGalleryService.prototype;
		const calls = [];
		const saved = {
			getExtensions: prototype.getExtensions,
			getExtensionsControlManifest:
				prototype.getExtensionsControlManifest,
			query: prototype.query,
		};
		prototype.query = async function (options, token) {
			calls.push({ method: "query", options, token });
			return {
				firstPage: ["upstream-query"],
				getPage: async () => [],
				pageSize: options?.pageSize ?? 50,
				total: 1,
			};
		};
		prototype.getExtensions = async function (infos, arg1, arg2) {
			calls.push({ arg1, arg2, infos, method: "getExtensions" });
			return ["upstream-getExtensions"];
		};
		prototype.getExtensionsControlManifest = async function () {
			calls.push({ method: "getExtensionsControlManifest" });
			return { upstream: true };
		};
		try {
			const instance = Object.create(
				provider.ExtensionGalleryServiceWithNoStorageService.prototype,
			);
			const options = { pageSize: 7, text: "extension" };
			assert.deepEqual(
				(await instance.query(options, "query-token")).firstPage,
				["upstream-query"],
			);
			assert.deepEqual(calls[0], {
				method: "query",
				options,
				token: "query-token",
			});

			assert.deepEqual(
				await instance.getExtensions(
					[{ id: "publisher.extension" }],
					{ compatible: true },
					"get-token",
				),
				["upstream-getExtensions"],
			);
			assert.equal(calls[1].method, "getExtensions");
			assert.equal(calls[1].arg2, "get-token");

			assert.deepEqual(await instance.getExtensionsControlManifest(), {
				upstream: true,
			});
			assert.equal(calls[2].method, "getExtensionsControlManifest");

			// With the Land host invoke installed, Mountain remains the path.
			const invoked = [];
			globalThis.__LAND_HOST__ = {
				Invoke: async (method, params) => {
					invoked.push({ method, params });
					return { galleryExtensions: [], total: 0 };
				},
			};
			instance.landProductService = { version: "1.118.0" };
			assert.deepEqual(
				(await instance.query({ text: "hosted" }, "token")).firstPage,
				[],
			);
			assert.equal(invoked.length, 1);
			assert.equal(invoked[0].method, "MountainIPCInvoke");
			assert.equal(invoked[0].params.method, "extensions:search");
			assert.equal(calls.length, 3);
		} finally {
			Object.assign(prototype, saved);
			withoutHost();
		}
	},
);

test("Land runtime override stylesheets only apply under html.land-runtime", () => {
	const rewriteSource = path.join(
		REPO_ROOT,
		"Element/Rest/Configuration/Source/Rewrite",
	);
	for (const [stylesheet, payload] of [
		["WorkbenchInteractivity.css", "WorkbenchInteractivity.ts"],
		["DisableLazyPaint.css", "DisableLazyPaint.ts"],
		["MacTitlebarOffset.css", "MacTitlebarOffset.ts"],
	]) {
		const css = fs
			.readFileSync(path.join(rewriteSource, "Style", stylesheet), "utf8")
			.replace(/\/\*[\s\S]*?\*\//g, "");
		const selectors = [];
		for (const rule of css.matchAll(/(^|\})\s*([^{}]+)\{/g)) {
			for (const selector of rule[2].split(",")) {
				const trimmed = selector.trim();
				if (trimmed) selectors.push(trimmed);
			}
		}
		assert.ok(selectors.length > 0, `${stylesheet} declares rules`);
		for (const selector of selectors) {
			assert.ok(
				selector.startsWith("html.land-runtime "),
				`${stylesheet} has an unscoped selector: ${selector}`,
			);
		}
		assert.ok(
			fs
				.readFileSync(
					path.join(rewriteSource, "Program/Payload", payload),
					"utf8",
				)
				.includes('classList.add("land-runtime")'),
			`${payload} adds the runtime class before boot`,
		);
	}
});

test(
	"TelemetryService delivers to upstream appenders without a Land host invoke",
	{ skip: !HAVE_COMPILED_TREE },
	async () => {
		withoutHost();
		const provider = await import(
			materializeProvider(
				"TelemetryService.ts",
				"vs/platform/telemetry/common/CELTelemetryService.js",
			)
		);
		const { TelemetryLevel } = await import(
			pathToFileURL(TELEMETRY_ENUM).href
		);
		const productService = {
			enabledTelemetryLevels: { error: true, usage: true },
		};

		const events = [];
		const service = new provider.TelemetryService(
			{
				appenders: [
					{
						flush: async () => {},
						log: (name, data) => events.push({ data, name }),
					},
				],
				telemetryLevel: TelemetryLevel.USAGE,
			},
			undefined,
			productService,
		);
		service.publicLog("simpleEvent", { answer: 42 });
		assert.equal(events.length, 1);
		assert.equal(events[0].name, "simpleEvent");
		assert.equal(events[0].data.answer, 42);
		service.dispose();

		// Appender errors must propagate exactly as upstream does.
		const failure = new Error("Telemetry appender failed");
		const throwing = new provider.TelemetryService(
			{
				appenders: [
					{
						flush: async () => {},
						log: (name) => {
							if (name === "boom") throw failure;
						},
					},
				],
				telemetryLevel: TelemetryLevel.USAGE,
			},
			undefined,
			productService,
		);
		assert.throws(
			() => throwing.publicLog("boom"),
			(candidate) => candidate === failure,
		);
		throwing.dispose();

		// Startup buffering is upstream's when no host invoke is installed.
		const buffered = [];
		const waiting = new provider.TelemetryService(
			{
				appenders: [
					{
						flush: async () => {},
						log: (name) => buffered.push(name),
					},
				],
				telemetryLevel: TelemetryLevel.USAGE,
				waitForExperimentProperties: true,
			},
			undefined,
			productService,
		);
		waiting.publicLog("early");
		assert.deepEqual(buffered, []);
		waiting.setExperimentProperty("abexp.assignmentcontext", "context");
		assert.deepEqual(buffered, ["early"]);
		waiting.dispose();

		// With the host invoke installed, events go to Mountain, not appenders.
		const forwarded = [];
		globalThis.__LAND_HOST__ = {
			Invoke: async (method, params) => {
				forwarded.push({ method, params });
			},
		};
		const hostedService = new provider.TelemetryService(
			{
				appenders: [
					{
						flush: async () => {},
						log: () => {
							throw new Error("hosted appender must not run");
						},
					},
				],
				telemetryLevel: TelemetryLevel.USAGE,
			},
			undefined,
			productService,
		);
		try {
			hostedService.publicLog("hostedEvent", { hosted: true });
			assert.equal(forwarded.length, 1);
			assert.equal(forwarded[0].method, "MountainIPCInvoke");
			assert.equal(
				forwarded[0].params.method,
				"customEndpointTelemetry:publicLog",
			);
			assert.equal(forwarded[0].params.params[0], "hostedEvent");
		} finally {
			hostedService.dispose();
			withoutHost();
		}
	},
);
