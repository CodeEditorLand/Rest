// Classification (task-160): local behavioural selftest for the Mountain-backed gallery provider plus source-level route checks over Mountain/Rest/Common/Sky wiring. Provider behaviour is the primary coverage; keep the route source checks until owner behavior tests replace them.
// Authored local behavioural selftest for the Mountain-backed extension gallery
// (`Element/Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService.ts`)
// and the source wiring around it.
//
// It loads the authored provider text in Node against small stub modules that
// mirror the upstream URI/VSBuffer/TargetPlatform/decorator contracts, drives
// every gallery method with a mocked Mountain invoke and checks the emitted
// `extensions:*` / `extensionGallery:*` calls, the mapped IGalleryExtension
// rows, download/manifest behaviour and the source-level route assertions.
// It does not build Land, touch the network or install anything.
//
// Run: node Element/Rest/Test/Substitute/Provider/gallery-service.selftest.mjs

import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const Here = path.dirname(fileURLToPath(import.meta.url));
const Root = path.resolve(Here, "../../../../..");
const ProviderSource = path.join(
	Root,
	"Element/Rest/Configuration/Source/Substitute/Provider/ExtensionGalleryService.ts",
);

const Temp = fs.mkdtempSync(path.join(os.tmpdir(), "land-gallery-provider-"));

function Write(Relative, Text) {
	const Target = path.join(Temp, Relative);
	fs.mkdirSync(path.dirname(Target), { recursive: true });
	fs.writeFileSync(Target, Text, "utf8");
}

function CopyLeaves(SourceDirectory, DestinationRelative) {
	for (const Entry of fs.readdirSync(SourceDirectory, { withFileTypes: true })) {
		const Source = path.join(SourceDirectory, Entry.name);
		if (Entry.isDirectory()) {
			CopyLeaves(
				Source,
				path.posix.join(DestinationRelative, Entry.name),
			);
			continue;
		}
		if (!Entry.name.endsWith(".ts")) continue;
		// Rest's TypeScript build strips this one type assertion before install.
		Write(
			path.posix.join(
				DestinationRelative,
				Entry.name.replace(/\.ts$/, ".js"),
			),
			fs
				.readFileSync(Source, "utf8")
				.replace(/\(globalThis as any\)/g, "globalThis"),
		);
	}
}

Write("package.json", JSON.stringify({ type: "module" }));

// --- Stub upstream modules (paths mirror the provider's relative imports) ---

Write(
	"Configuration/base/common/uri.js",
	[
		"export const URI = {",
		"\trevive: (Value) => Value,",
		"\tfile: (Path) => ({ $mid: 1, scheme: 'file', authority: '', path: Path, query: '', fragment: '' }),",
		"};",
	].join("\n"),
);

Write(
	"Configuration/base/common/buffer.js",
	"export const VSBuffer = { wrap: (Bytes) => Bytes };\n",
);

Write(
	"Configuration/Source/extensions/common/extensions.js",
	[
		"export const TargetPlatform = {",
		"\tUNIVERSAL: 'universal', UNKNOWN: 'unknown', UNDEFINED: 'undefined', WEB: 'web',",
		"};",
	].join("\n"),
);

for (const [File, Name] of [
	["Source/configuration/common/configuration.js", "IConfigurationService"],
	["Source/environment/common/environment.js", "IEnvironmentService"],
	["Source/files/common/files.js", "IFileService"],
	["Source/log/common/log.js", "ILogService"],
	["Source/product/common/productService.js", "IProductService"],
	["Source/request/common/request.js", "IRequestService"],
	["Source/storage/common/storage.js", "IStorageService"],
	["Source/telemetry/common/telemetry.js", "ITelemetryService"],
	[
		"Source/Substitute/Provider/extensionGalleryManifest.js",
		"IExtensionGalleryManifestService",
	],
]) {
	Write(`Configuration/${File}`, `export function ${Name}() {}\n`);
}

Write(
	"Configuration/Source/Substitute/Provider/extensionManagement.js",
	[
		"export function IAllowedExtensionsService() {}",
		"export function toTargetPlatform(Value) { return Value || 'universal'; }",
		"export function isTargetPlatformCompatible(Target, All, Wanted) {",
		"\treturn Target === Wanted || Target === 'universal' || Target === 'undefined' || All.includes(Wanted);",
		"}",
	].join("\n"),
);

Write(
	"Configuration/Source/extensions/common/extensionValidator.js",
	[
		"export function isEngineValid(Engine, Version) {",
		"\tif (!Engine || Engine === '*') return true;",
		"\tconst Want = String(Engine).replace(/^[\\^~>=]+/, '').split('.').map(Number);",
		"\tconst Have = String(Version).split('-')[0].split('.').map(Number);",
		"\tfor (let Index = 0; Index < 3; Index++) {",
		"\t\tconst W = Want[Index] ?? 0;",
		"\t\tconst H = Have[Index] ?? 0;",
		"\t\tif (H > W) return true;",
		"\t\tif (H < W) return false;",
		"\t}",
		"\treturn true;",
		"}",
	].join("\n"),
);

Write(
	"Configuration/Source/Substitute/Provider/CELNativeExtensionGalleryService.js",
	[
		"export class AbstractExtensionGalleryService {",
		"\tconstructor(...Args) { this.nativeArguments = Args; }",
		"\tisEnabled() { return false; }",
		"\tasync getManifest() { return null; }",
		"}",
		"export const getBlockingInfo = () => undefined;",
		"export const sortExtensionVersions = (Versions) => Versions;",
		"export const filterLatestExtensionVersionsForTargetPlatform = (Versions) => Versions;",
		"export const getGalleryLinkTemplate = () => '';",
	].join("\n"),
);

const ProviderDirectory = path.join(
	Temp,
	"Configuration/Source/Substitute/Provider",
);
fs.mkdirSync(ProviderDirectory, { recursive: true });
const ProviderCopy = path.join(ProviderDirectory, "ExtensionGalleryService.ts");
fs.copyFileSync(ProviderSource, ProviderCopy);
CopyLeaves(
	path.join(path.dirname(ProviderSource), "ExtensionGalleryService"),
	"Configuration/Source/Substitute/Provider/ExtensionGalleryService",
);

const Provider = await import(pathToFileURL(ProviderCopy).href);

// --- Mocked Mountain host ---------------------------------------------------

const Calls = [];
let Handler = async () => null;

function InstallHost() {
	Calls.length = 0;
	globalThis.__LAND_HOST__ = {
		Invoke: async (Channel, Payload) => {
			Calls.push({
				Channel,
				Method: Payload.method,
				Params: Payload.params,
			});
			return await Handler(Payload.method, Payload.params);
		},
	};
	delete globalThis.__LAND_HOST_INVOKE__;
}

function RemoveHost() {
	delete globalThis.__LAND_HOST__;
	delete globalThis.__LAND_HOST_INVOKE__;
}

function MakeProvider({ copy } = {}) {
	const Copied = [];
	const Written = [];
	const FileService = {
		copy: async (From, To, Overwrite) => {
			Copied.push({ From, Overwrite, To });
			if (copy) await copy(From, To, Overwrite);
		},
		writeFile: async (Location, Bytes) => {
			Written.push({ Bytes, Location });
		},
	};
	const Product = {
		date: "2026-12-01T00:00:00Z",
		extensionsGallery: {
			itemUrl: "https://open-vsx.org/extension/{publisher}/{name}",
			resourceUrlTemplate:
				"https://open-vsx.org/api/{publisher}/{name}/{version}/file/{path}",
			serviceUrl: "https://open-vsx.org/api",
		},
		nameShort: "Land",
		quality: "stable",
		version: "1.118.0",
	};
	const Gallery = new Provider.AbstractExtensionGalleryService(
		undefined,
		{},
		{},
		{ disableTelemetry: true, isBuilt: true },
		{},
		FileService,
		Product,
		{ getValue: () => undefined },
		{ isAllowed: () => true },
		{
			extensionGalleryManifestStatus: 1,
			getExtensionGalleryManifest: async () => ({ resources: [] }),
		},
	);
	return { Copied, Gallery, Product, Written };
}

/** One Mountain gallery row in the shape `Version::Shape::Extension_Shape` emits. */
function Row({
	id = "acme.hello",
	version = "1.0.0",
	platform = "universal",
	preRelease = false,
	engine = "^1.75.0",
	hasPreReleaseVersion = preRelease,
	hasReleaseVersion = !preRelease,
	versions = null,
} = {}) {
	const [Publisher, Name] = id.split(".");
	const Base = `https://open-vsx.org/api/${Publisher}/${Name}/${version}/file/${Publisher}.${Name}-${version}`;
	return {
		categories: ["Other"],
		description: "Demo extension",
		displayName: `Hello ${Name}`,
		engine,
		hasPreReleaseVersion,
		hasReleaseVersion,
		iconUrl: `${Base}.png`,
		identifier: { id },
		installCount: 123,
		lastUpdated: 1760000000000,
		name: Name,
		preRelease,
		publishedDate: 1760000000000,
		publisher: { displayName: Publisher, publisherName: Publisher },
		publisherDisplayName: Publisher,
		rating: 4.5,
		shortDescription: "Demo extension",
		tags: ["demo"],
		targetPlatform: platform,
		versions: versions ?? [
			{
				assetUri: `${Base}.vsix`,
				engine,
				fallbackAssetUri: `${Base}.vsix`,
				files: [
					{
						assetType:
							"Microsoft.VisualStudio.Services.VSIXPackage",
						source: `${Base}.vsix`,
					},
					{
						assetType:
							"Microsoft.VisualStudio.Services.VsixSignature",
						source: `${Base}.sigzip`,
					},
				],
				isPreReleaseVersion: preRelease,
				properties: [],
				targetPlatform: platform,
				version,
			},
		],
	};
}

const Tests = [];
const Test = (Name, Body) => Tests.push({ Body, Name });

Test(
	"isEnabled follows the Land host invoke and falls back to native status",
	async () => {
		RemoveHost();
		const { Gallery } = MakeProvider();
		assert.equal(Gallery.isEnabled(), false);
		InstallHost();
		assert.equal(Gallery.isEnabled(), true);
	},
);

Test(
	"query sends one options object to extensions:search and maps Mountain rows",
	async () => {
		InstallHost();
		const { Gallery } = MakeProvider();
		Handler = async (Method, Params) => {
			assert.equal(Method, "extensions:search");
			assert.equal(Params.length, 1);
			assert.equal(Params[0].text, "category:themes hello");
			assert.equal(Params[0].category, "themes");
			assert.equal(Params[0].pageSize, 10);
			assert.equal(Params[0].offset, 0);
			assert.equal(Params[0].sortBy, "InstallCount");
			assert.equal(Params[0].sortOrder, "Descending");
			assert.equal(Params[0].compatible, true);
			assert.equal(Params[0].preRelease, false);
			assert.equal(Params[0].targetPlatform, "win32-x64");
			assert.deepEqual(Params[0].productVersion, {
				date: "2026-12-01T00:00:00Z",
				version: "1.118.0",
			});
			return {
				galleryExtensions: [
					Row({
						hasPreReleaseVersion: true,
						hasReleaseVersion: false,
						preRelease: true,
					}),
				],
				total: 3,
			};
		};
		const Pager = await Gallery.query(
			{
				compatible: true,
				pageSize: 10,
				sortBy: "installs",
				sortOrder: 2,
				targetPlatform: "win32-x64",
				text: "category:themes hello",
			},
			{ isCancellationRequested: false },
		);
		assert.equal(Pager.total, 3);
		assert.equal(Pager.pageSize, 10);
		assert.equal(Pager.firstPage.length, 1);
		const Extension = Pager.firstPage[0];
		assert.equal(Extension.identifier.id, "acme.hello");
		assert.equal(Extension.version, "1.0.0");
		assert.equal(Extension.properties.targetPlatform, "universal");
		assert.equal(Extension.properties.engine, "^1.75.0");
		assert.equal(Extension.properties.isPreReleaseVersion, true);
		assert.equal(Extension.hasPreReleaseVersion, true);
		assert.equal(Extension.hasReleaseVersion, false);
		assert.equal(Extension.isSigned, true);
		assert.equal(Extension.assets.signature.uri.endsWith(".sigzip"), true);
		assert.equal(Extension.assets.download.uri.endsWith(".vsix"), true);
		assert.equal(Extension.assets.icon.uri.endsWith(".png"), true);
		assert.deepEqual(Extension.allTargetPlatforms, ["universal"]);
		assert.equal(
			Extension.detailsLink,
			"https://open-vsx.org/extension/acme/hello",
		);
		assert.equal(Extension.publisher, "acme");
		assert.equal(Extension.name, "hello");
		assert.equal(Extension.displayName, "Hello hello");
		assert.equal(Extension.installCount, 123);
		// The next page asks for offset = pageIndex * pageSize.
		Handler = async (Method, Params) => {
			assert.equal(Method, "extensions:search");
			assert.equal(Params[0].offset, 10);
			return { galleryExtensions: [], total: 3 };
		};
		assert.deepEqual(await Pager.getPage(1), []);
		// An unreachable host degrades to an empty pager instead of throwing.
		Handler = async () => {
			throw new Error("offline");
		};
		const Empty = await Gallery.query(
			{ text: "x" },
			{ isCancellationRequested: false },
		);
		assert.deepEqual(Empty.firstPage, []);
		assert.equal(Empty.total, 0);
	},
);

Test(
	"getExtensions forwards identifiers/options and splits queryAllVersions",
	async () => {
		InstallHost();
		const { Gallery } = MakeProvider();
		const Seen = [];
		Handler = async (Method, Params) => {
			Seen.push({ Method, Params });
			return [
				Row({
					hasPreReleaseVersion: true,
					hasReleaseVersion: false,
					id: "acme.one",
					preRelease: true,
				}),
				Row({ id: "acme.two" }),
			];
		};
		const Rows = await Gallery.getExtensions(
			[{ id: "acme.one", preRelease: true }],
			{
				compatible: true,
				includeBlockedVersions: true,
				queryAllVersions: true,
				targetPlatform: "win32-x64",
			},
			{ isCancellationRequested: false },
		);
		assert.equal(Rows.length, 2);
		assert.equal(Seen[0].Method, "extensions:query");
		assert.deepEqual(Seen[0].Params[0], ["acme.one"]);
		assert.deepEqual(Seen[0].Params[1], {
			compatible: true,
			includeBlockedVersions: true,
			preRelease: true,
			productVersion: {
				date: "2026-12-01T00:00:00Z",
				version: "1.118.0",
			},
			queryAllVersions: true,
			source: undefined,
			targetPlatform: "win32-x64",
			version: "",
		});
		assert.equal(Rows[0].properties.isPreReleaseVersion, true);
		assert.equal(Rows[0].hasPreReleaseVersion, true);
		assert.equal(Rows[0].hasReleaseVersion, false);
		// Multiple identifiers with queryAllVersions: one query per identifier.
		Seen.length = 0;
		Handler = async (Method, Params) => {
			Seen.push({ Method, Params });
			return [Row({ id: Params[0][0] })];
		};
		assert.equal(
			(
				await Gallery.getExtensions(
					[{ id: "acme.one" }, { id: "acme.two" }],
					{ queryAllVersions: true },
					{ isCancellationRequested: false },
				)
			).length,
			2,
		);
		assert.equal(Seen.length, 2);
		assert.deepEqual(
			Seen.map((Each) => Each.Params[0][0]),
			["acme.one", "acme.two"],
		);
		// Without queryAllVersions: one query carrying both identifiers.
		Seen.length = 0;
		Handler = async (Method, Params) => {
			Seen.push({ Method, Params });
			return [Row({ id: "acme.one" })];
		};
		await Gallery.getExtensions(
			[{ id: "acme.one" }, { id: "acme.two" }],
			{ targetPlatform: "win32-x64" },
			{ isCancellationRequested: false },
		);
		assert.equal(Seen.length, 1);
		assert.deepEqual(Seen[0].Params[0], ["acme.one", "acme.two"]);
		// The token-only call shape (`getExtensions(infos, token)`) also works.
		Seen.length = 0;
		await Gallery.getExtensions([{ id: "acme.one" }], {
			isCancellationRequested: false,
		});
		assert.equal(Seen.length, 1);
		assert.equal(Seen[0].Params[1].queryAllVersions, false);
		// Empty identifier list never reaches Mountain.
		Seen.length = 0;
		assert.deepEqual(
			await Gallery.getExtensions([], { isCancellationRequested: false }),
			[],
		);
		assert.equal(Seen.length, 0);
	},
);

Test(
	"version history merges platforms and compatibility filters work",
	async () => {
		InstallHost();
		const { Gallery } = MakeProvider();
		const Versions = [
			{
				engine: "^1.75.0",
				files: [],
				isPreReleaseVersion: false,
				targetPlatform: "win32-x64",
				version: "1.2.0",
			},
			{
				engine: "^1.75.0",
				files: [],
				isPreReleaseVersion: false,
				targetPlatform: "universal",
				version: "1.2.0",
			},
			{
				engine: "^1.60.0",
				files: [],
				isPreReleaseVersion: false,
				targetPlatform: "universal",
				version: "1.0.0",
			},
			{
				engine: "^9.0.0",
				files: [],
				isPreReleaseVersion: false,
				targetPlatform: "universal",
				version: "2.0.0",
			},
		];
		let QueryCalls = 0;
		Handler = async (Method, Params) => {
			assert.equal(Method, "extensions:query");
			QueryCalls += 1;
			assert.equal(Params[1].compatible, QueryCalls === 2);
			return [
				Row({ engine: "^9.0.0", version: "2.0.0", versions: Versions }),
			];
		};
		const All = await Gallery.getAllVersions(
			{ id: "acme.hello" },
			true,
			"win32-x64",
		);
		assert.deepEqual(
			All.map((Each) => Each.version),
			["1.2.0", "1.0.0", "2.0.0"],
		);
		assert.deepEqual(All[0].targetPlatforms, ["win32-x64", "universal"]);
		assert.deepEqual(
			(
				await Gallery.getAllCompatibleVersions(
					{ id: "acme.hello" },
					true,
					"win32-x64",
				)
			).map((Each) => Each.version),
			["1.2.0", "1.0.0"],
		);
		assert.equal(QueryCalls, 2);
		Handler = async () => [Row({ engine: "^9.0.0", version: "2.0.0" })];
		const [Bad] = await Gallery.getExtensions(
			[{ id: "acme.hello" }],
			{},
			{ isCancellationRequested: false },
		);
		assert.equal(Bad.version, "2.0.0");
		assert.equal(
			await Gallery.isExtensionCompatible(Bad, true, "win32-x64", {
				version: "1.118.0",
			}),
			false,
		);
		const Good = {
			...Bad,
			allTargetPlatforms: ["universal"],
			properties: {
				engine: "^1.75.0",
				isPreReleaseVersion: false,
				targetPlatform: "universal",
			},
		};
		assert.equal(
			await Gallery.isExtensionCompatible(Good, true, "win32-x64", {
				version: "1.118.0",
			}),
			true,
		);
		assert.equal(
			await Gallery.isExtensionCompatible(Good, true, "win32-x64", {
				version: "1.60.0",
			}),
			false,
		);
		Handler = async () => [
			Row({ engine: "^1.75.0", version: "1.2.0", versions: Versions }),
		];
		assert.equal(
			(
				await Gallery.getCompatibleExtension(Bad, true, "win32-x64", {
					version: "1.118.0",
				})
			)?.version,
			"1.2.0",
		);
	},
);

Test(
	"download copies the Mountain cache URI and retries once after a copy failure",
	async () => {
		InstallHost();
		let Attempts = 0;
		const { Gallery, Copied } = MakeProvider({
			copy: async () => {
				Attempts += 1;
				if (Attempts === 1) throw new Error("cache cleaned");
			},
		});
		const DownloadCalls = [];
		Handler = async (Method, Params) => {
			if (Method === "extensions:download") {
				DownloadCalls.push(Params);
				return {
					$mid: 1,
					authority: "",
					fragment: "",
					path: "/C:/Users/x/.fiddee/cache/extensions/acme.hello-1.0.0.vsix",
					query: "",
					scheme: "file",
				};
			}
			return null;
		};
		await Gallery.download(
			{
				identifier: { id: "acme.hello" },
				properties: {
					isPreReleaseVersion: false,
					targetPlatform: "universal",
				},
				version: "1.0.0",
			},
			{ path: "/C:/tmp/hello.vsix", scheme: "file" },
			2,
		);
		assert.equal(Attempts, 2);
		assert.equal(DownloadCalls.length, 2);
		assert.deepEqual(DownloadCalls[0], [
			"acme.hello",
			"1.0.0",
			"universal",
		]);
		assert.equal(Copied[0].Overwrite, true);
		assert.equal(Copied[0].From.$mid, 1);
		assert.deepEqual(Copied[0].To, {
			path: "/C:/tmp/hello.vsix",
			scheme: "file",
		});
		// No pinned version: the options object travels as the trailing argument.
		DownloadCalls.length = 0;
		await Gallery.download(
			{
				identifier: { id: "acme.hello" },
				properties: {
					isPreReleaseVersion: true,
					targetPlatform: "win32-x64",
				},
				version: "",
			},
			{ path: "/C:/tmp/hello.vsix", scheme: "file" },
			2,
		);
		assert.deepEqual(DownloadCalls[0], [
			"acme.hello",
			"",
			"win32-x64",
			{
				compatible: true,
				preRelease: true,
				productVersion: "1.118.0",
			},
		]);
		// A missing identifier refuses before invoking Mountain.
		await assert.rejects(
			() =>
				Gallery.download(
					{ properties: {} },
					{ path: "/C:/tmp/x.vsix", scheme: "file" },
					2,
				),
			/requires an identifier/,
		);
	},
);

Test(
	"getManifest downloads, reads through Mountain, caches success and retries null",
	async () => {
		InstallHost();
		const { Gallery } = MakeProvider();
		let ManifestCalls = 0;
		let DownloadCalls = 0;
		let FailManifest = true;
		Handler = async (Method, Params) => {
			if (Method === "extensions:download") {
				DownloadCalls += 1;
				return {
					$mid: 1,
					path: "/C:/cache/acme.hello-1.0.0.vsix",
					scheme: "file",
				};
			}
			if (Method === "extensions:getManifest") {
				ManifestCalls += 1;
				assert.equal(Params.length, 1);
				assert.equal(Params[0].scheme, "file");
				if (FailManifest) {
					FailManifest = false;
					throw new Error("transient read failure");
				}
				return { name: "hello", publisher: "acme", version: "1.0.0" };
			}
			return null;
		};
		const Extension = {
			identifier: { id: "acme.hello" },
			properties: { targetPlatform: "universal" },
			version: "1.0.0",
		};
		assert.equal(
			await Gallery.getManifest(Extension, {
				isCancellationRequested: false,
			}),
			null,
		);
		assert.equal(
			(
				await Gallery.getManifest(Extension, {
					isCancellationRequested: false,
				})
			).name,
			"hello",
		);
		assert.equal(
			(
				await Gallery.getManifest(Extension, {
					isCancellationRequested: false,
				})
			).name,
			"hello",
		);
		// First attempt failed the manifest read (null is not cached and the cached
		// download URI is dropped), the second re-downloaded and succeeded, the
		// third was served from the manifest cache.
		assert.equal(DownloadCalls, 2);
		assert.equal(ManifestCalls, 2);
	},
);

Test(
	"getReadme/getChangelog use the resource template, fall back to Mountain, honour cancellation",
	async () => {
		InstallHost();
		const { Gallery, Product } = MakeProvider();
		const Fetched = [];
		const OriginalFetch = globalThis.fetch;
		try {
			globalThis.fetch = async (Url) => {
				Fetched.push(String(Url));
				return { ok: true, text: async () => "README from template" };
			};
			const Extension = {
				identifier: { id: "acme.hello" },
				name: "hello",
				publisher: "acme",
				version: "1.0.0",
			};
			assert.equal(
				await Gallery.getReadme(Extension, {
					isCancellationRequested: false,
				}),
				"README from template",
			);
			assert.equal(
				Fetched[0],
				"https://open-vsx.org/api/acme/hello/1.0.0/file/README.md",
			);
			globalThis.fetch = async () => {
				throw new Error("offline");
			};
			Handler = async (Method, Params) => {
				assert.equal(Method, "extensionGallery:getReadme");
				assert.deepEqual(Params, ["acme.hello", "1.0.0"]);
				return "README from mountain";
			};
			assert.equal(
				await Gallery.getReadme(Extension, {
					isCancellationRequested: false,
				}),
				"README from mountain",
			);
			Product.extensionsGallery.resourceUrlTemplate = "";
			Handler = async (Method, Params) => {
				assert.equal(Method, "extensionGallery:getChangelog");
				assert.deepEqual(Params, ["acme.hello", "1.0.0"]);
				return "CHANGELOG from mountain";
			};
			assert.equal(
				await Gallery.getChangelog(Extension, {
					isCancellationRequested: false,
				}),
				"CHANGELOG from mountain",
			);
			globalThis.fetch = async () => {
				throw new Error("must not fetch after cancellation");
			};
			Handler = async () => {
				throw new Error("must not invoke after cancellation");
			};
			assert.equal(
				await Gallery.getReadme(Extension, {
					isCancellationRequested: true,
				}),
				"",
			);
		} finally {
			globalThis.fetch = OriginalFetch;
		}
	},
);

Test(
	"control manifest and signature archive are fetched from Mountain/assets",
	async () => {
		InstallHost();
		const { Gallery, Written } = MakeProvider();
		const Control = {
			autoUpdate: {},
			deprecated: {},
			malicious: [],
			search: [],
		};
		Handler = async (Method) => {
			if (Method === "extensions:getExtensionsControlManifest")
				return Control;
			return null;
		};
		assert.deepEqual(await Gallery.getExtensionsControlManifest(), Control);
		Handler = async () => {
			throw new Error("down");
		};
		assert.deepEqual(await Gallery.getExtensionsControlManifest(), Control);
		const OriginalFetch = globalThis.fetch;
		try {
			globalThis.fetch = async () => ({
				arrayBuffer: async () => new Uint8Array([1, 2, 3]).buffer,
				ok: true,
			});
			await Gallery.downloadSignatureArchive(
				{
					assets: {
						signature: {
							uri: "https://open-vsx.org/api/acme/hello/1.0.0/file/acme.hello-1.0.0.sigzip",
						},
					},
					identifier: { id: "acme.hello" },
				},
				{ path: "/C:/tmp/hello.sigzip", scheme: "file" },
				{ isCancellationRequested: false },
			);
			assert.equal(Written.length, 1);
			assert.equal(Written[0].Location.path, "/C:/tmp/hello.sigzip");
			assert.equal(Written[0].Bytes.length, 3);
			await assert.rejects(
				() =>
					Gallery.downloadSignatureArchive(
						{
							assets: { signature: null },
							identifier: { id: "acme.hello" },
						},
						{ path: "/C:/tmp/x.sigzip", scheme: "file" },
					),
				/No signature asset found/,
			);
		} finally {
			globalThis.fetch = OriginalFetch;
		}
	},
);

Test(
	"source wiring: gallery routes, install options and trust-anchor policy exist",
	() => {
		const Read = (Relative) =>
			fs.readFileSync(path.join(Root, Relative), "utf8");
		const ProviderRoot = path.join(
			Root,
			"Element/Rest/Configuration/Source/Substitute/Provider",
		);
		const CollectLeaves = (Directory, Files) => {
			for (const Entry of fs.readdirSync(Directory, { withFileTypes: true })) {
				const Full = path.join(Directory, Entry.name);
				if (Entry.isDirectory()) {
					CollectLeaves(Full, Files);
				} else if (Entry.name.endsWith(".ts")) {
					Files.push(Full);
				}
			}
			return Files;
		};
		const Source = [
			fs.readFileSync(
				path.join(ProviderRoot, "ExtensionGalleryService.ts"),
				"utf8",
			),
			...CollectLeaves(
				path.join(ProviderRoot, "ExtensionGalleryService"),
				[],
			).map((File) => fs.readFileSync(File, "utf8")),
		].join("\n");
		assert.equal(Source.includes("open-vsx.org"), false);
		assert.equal(Source.includes("__LAND_EXTENSIONS_GALLERY__"), true);
		assert.equal(Source.includes("vscode:extension/"), true);
		assert.equal(
			Source.includes('MountainInvoke("extensions:search"'),
			true,
		);
		assert.equal(
			Source.includes('MountainInvoke("extensions:query"'),
			true,
		);
		assert.equal(Source.includes('"extensions:download"'), true);
		assert.equal(Source.includes('"extensions:getManifest"'), true);
		assert.equal(Source.includes('"extensionGallery:getReadme"'), true);
		const Product = JSON.parse(Read("Element/Sky/Public/product.json"));
		assert.equal(
			Product.extensionsGallery.serviceUrl,
			"https://open-vsx.org/api",
		);
		assert.equal(
			Array.isArray(Product.extensionsGallery.trustedSignerSHA256),
			true,
		);
		for (const Pin of Product.extensionsGallery.trustedSignerSHA256) {
			assert.match(String(Pin), /^[0-9a-fA-F]{64}$/);
		}
		const Route = Read(
			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extensions/ExtensionsRouter/Routing/route.rs",
		);
		for (const Token of [
			"Extensions_Install",
			"Extensions_Uninstall",
			"Extensions_Download",
			"Extensions_Reinstall",
			"Extensions_Search",
			"Extensions_Query",
			"Extensions_Get_Manifest",
			"Extensions_Get_Installed",
			"Extensions_Update_Metadata",
			"Extensions_Set_Disabled",
			"Extensions_Get_Extensions_Control_Manifest",
			"Extensions_Activate",
			'"extensions:setEnabled"',
			'"extensions:installFromGallery"',
			'"extensions:installGalleryExtensions"',
			'"extensions:installFromLocation"',
			'"extensions:uninstallExtensions"',
		]) {
			assert.equal(
				Route.includes(Token),
				true,
				`route.rs must handle ${Token}`,
			);
		}
		assert.equal(
			Route.includes("Install_Options::Operation(Some(&Options))"),
			true,
		);
		assert.equal(Route.includes("vec![json!(Identifier), Options]"), true);
		assert.equal(Route.includes("vec![URI, Options]"), true);
		assert.equal(
			Route.includes("Install_From_Gallery::Fn(&Extension, &Options,"),
			true,
		);
		const Install = Read(
			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extension/ExtensionInstall/Fn.rs",
		);
		assert.equal(Install.includes("Install_Options::Persist"), true);
		assert.equal(Install.includes("Install_Options::Metadata"), true);
		assert.equal(Install.includes('"operation": Operation'), true);
		assert.equal(Install.includes('"updated": Operation == 3'), true);
		assert.equal(Install.includes("ProfileLocationKey.as_deref()"), true);
		const FromGallery = Read(
			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extensions/ExtensionsRouter/Envelope/Install_From_Gallery.rs",
		);
		assert.equal(FromGallery.includes("Options:&Value"), true);
		assert.equal(FromGallery.includes("if Options.is_object()"), true);
		const GalleryRoute = Read(
			"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/ExtensionManagement/Extensions/GalleryManifest/Contract/Route.rs",
		);
		for (const Subcommand of [
			"getManifest",
			"getExtensions",
			"search",
			"download",
			"getTargetPlatform",
			"getExtensionsControlManifest",
			"getGalleryManifest",
			"getReadme",
			"getChangelog",
			"reportStatistic",
		]) {
			assert.equal(GalleryRoute.includes(`"${Subcommand}"`), true);
		}
		assert.equal(
			Read(
				"Element/Common/Configuration/Source/Domain/Probe/Extensions/Gallery.rs",
			).includes("Trusted_Signer_SHA256"),
			true,
		);
		const Trust = Read(
			"Element/Mountain/Configuration/Source/ExtensionManagement/VSIXInstaller/Verify/Trusted_Signer_SHA256.rs",
		);
		assert.equal(
			Trust.includes("LAND_EXTENSION_TRUST_ANCHOR_SHA256"),
			true,
		);
		assert.equal(Trust.includes("pub(crate) fn Collect"), true);
		assert.equal(Trust.includes("pub(crate) fn Matches"), true);
		const Require = Read(
			"Element/Mountain/Configuration/Source/ExtensionManagement/VSIXInstaller/Verify/Verify_Signature_Archive/Require_Trusted.rs",
		);
		assert.equal(Require.includes("TrustedAnchor"), true);
		assert.equal(Require.includes("With_Anchors"), true);
		assert.equal(
			Read(
				"Element/Rest/Configuration/Source/Substitute/Install/Provider/Gallery.rs",
			).includes("CELNativeExtensionGalleryService.js"),
			true,
		);
	},
);

// --- Run -------------------------------------------------------------------

let Failed = 0;
try {
	for (const { Name, Body } of Tests) {
		try {
			await Body();
			console.log(`ok - ${Name}`);
		} catch (Error) {
			Failed += 1;
			console.error(`not ok - ${Name}`);
			console.error(Error?.stack ?? Error);
		}
	}
} finally {
	RemoveHost();
	fs.rmSync(Temp, { force: true, recursive: true });
}

console.log(`\n${Tests.length - Failed}/${Tests.length} passed`);
if (Failed > 0) process.exitCode = 1;
