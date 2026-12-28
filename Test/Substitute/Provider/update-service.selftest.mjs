// Authored local behavioural selftest for the Mountain-backed update provider
// (`Element/Rest/Configuration/Source/Substitute/Provider/UpdateService.ts`).
//
// It loads the authored provider text in Node against small stub modules that
// mirror the upstream `State`/`UpdateType` factories, drives every update
// method with a mocked Mountain invoke and checks the emitted states, the raw
// `update:*` wire names and the refusal paths. It does not build Land, touch
// the network or open an installer.
//
// Run: node Element/Rest/Test/Substitute/Provider/update-service.selftest.mjs

import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const Here = path.dirname(fileURLToPath(import.meta.url));
const Root = path.resolve(Here, "../../../../..");
const ProviderSource = path.join(
	Root,
	"Element/Rest/Configuration/Source/Substitute/Provider/UpdateService.ts",
);

const Temp = fs.mkdtempSync(path.join(os.tmpdir(), "land-update-provider-"));

function Write(Relative, Text) {
	const Target = path.join(Temp, Relative);
	fs.mkdirSync(path.dirname(Target), { recursive: true });
	fs.writeFileSync(Target, Text, "utf8");
}

Write("package.json", JSON.stringify({ type: "module" }));

Write(
	"base/common/event.js",
	[
		"export class Emitter {",
		"\tconstructor() { this.Listeners = new Set(); }",
		"\tget event() {",
		"\t\treturn (Listener) => {",
		"\t\t\tthis.Listeners.add(Listener);",
		"\t\t\treturn { dispose: () => this.Listeners.delete(Listener) };",
		"\t\t};",
		"\t}",
		"\tfire(Value) { for (const Listener of [...this.Listeners]) Listener(Value); }",
		"}",
	].join("\n"),
);

Write(
	"base/common/lifecycle.js",
	[
		"export class Disposable {",
		"\t_register(Value) { (this.Disposables ??= []).push(Value); return Value; }",
		"\tdispose() { for (const Value of this.Disposables ?? []) Value?.dispose?.(); }",
		"}",
	].join("\n"),
);

Write(
	"platform/configuration/common/configuration.js",
	"export function IConfigurationService() {}\n",
);

Write(
	"platform/instantiation/common/extensions.js",
	[
		"export const InstantiationType = { Eager: 0, Delayed: 1 };",
		"export const Registered = [];",
		"export function registerSingleton(Identifier, Constructor, Type) {",
		"\tRegistered.push({ Identifier, Constructor, Type });",
		"}",
	].join("\n"),
);

// Mirrors `vs/platform/update/common/update.ts`: StateType strings, UpdateType
// ordinals and every factory signature the provider calls.
Write(
	"platform/update/common/update.js",
	[
		"export const IUpdateService = Symbol.for('test.IUpdateService');",
		"export const UpdateType = { Setup: 0, Archive: 1, Snap: 2 };",
		"export const State = {",
		"\tIdle: (updateType, error, notAvailable) => ({ type: 'idle', updateType, error, notAvailable }),",
		"\tCheckingForUpdates: (explicit) => ({ type: 'checking for updates', explicit }),",
		"\tAvailableForDownload: (update, canInstall) => ({ type: 'available for download', update, canInstall }),",
		"\tDownloading: (update, explicit, overwrite, downloadedBytes, totalBytes, startTime) => ({ type: 'downloading', update, explicit, overwrite, downloadedBytes, totalBytes, startTime }),",
		"\tDownloaded: (update, explicit, overwrite) => ({ type: 'downloaded', update, explicit, overwrite }),",
		"\tUpdating: (update, explicit, currentProgress, maxProgress) => ({ type: 'updating', update, explicit, currentProgress, maxProgress }),",
		"\tReady: (update, explicit, overwrite) => ({ type: 'ready', update, explicit, overwrite }),",
		"\tRestarting: (update) => ({ type: 'restarting', update }),",
		"};",
	].join("\n"),
);

// Four directories deep so the provider's `../../../../base/...` specifiers
// resolve to the stub modules under the temporary root.
const ProviderDirectory = path.join(Temp, "a/b/c/d");
fs.mkdirSync(ProviderDirectory, { recursive: true });
const ProviderCopy = path.join(ProviderDirectory, "UpdateService.mjs");
fs.copyFileSync(ProviderSource, ProviderCopy);

const UpdateStub = await import(
	pathToFileURL(path.join(Temp, "platform/update/common/update.js")).href
);
const ExtensionsStub = await import(
	pathToFileURL(
		path.join(Temp, "platform/instantiation/common/extensions.js"),
	).href
);
const Provider = await import(pathToFileURL(ProviderCopy).href);

const Calls = [];
let Handler = async () => ({});

function InstallHost() {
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

function MakeConfiguration(Mode = "default") {
	return {
		Value: Mode,
		getValue(Key) {
			return Key === "update.mode" ? this.Value : undefined;
		},
	};
}

function Flush() {
	return new Promise((Resolve) => setImmediate(Resolve));
}

async function Construct(Mode = "default") {
	const Service = new Provider.MountainUpdateService(MakeConfiguration(Mode));
	const Events = [];
	Service.onStateChange((StateValue) => Events.push(StateValue.type));
	await Flush();
	await Flush();
	return { Events, Service };
}

let Passed = 0;
function Check(Name, Function) {
	Function();
	Passed += 1;
	console.log(`  ok ${Name}`);
}

InstallHost();

// Registration surface.
Check("registers MountainUpdateService for IUpdateService eagerly", () => {
	assert.equal(ExtensionsStub.Registered.length, 1);
	assert.equal(
		ExtensionsStub.Registered[0].Identifier,
		UpdateStub.IUpdateService,
	);
	assert.equal(
		ExtensionsStub.Registered[0].Constructor,
		Provider.MountainUpdateService,
	);
	assert.equal(ExtensionsStub.Registered[0].Type, 0);
	assert.equal(Provider.UpdateService, Provider.MountainUpdateService);
	assert.equal(Provider.BrowserUpdateService, Provider.MountainUpdateService);
});

// Initial state adoption from the cached installer.
{
	Handler = async (Method) => {
		if (Method === "update:_getInitialState") {
			return {
				explicit: false,
				overwrite: false,
				type: "downloaded",
				update: {
					path: "C:/cache/Land-1.2.3.exe",
					productVersion: "1.2.3",
					timestamp: "2026-01-01T00:00:00Z",
					url: "https://example.invalid/1.2.3",
					version: "v1.2.3",
				},
			};
		}
		return {};
	};
	const { Service, Events } = await Construct();
	Check("adopts a cached newer installer as downloaded", () => {
		assert.equal(Service.state.type, "downloaded");
		assert.equal(Service.state.update.path, "C:/cache/Land-1.2.3.exe");
		assert.equal(Service.state.update.version, "v1.2.3");
		assert.equal(
			Service.state.update.timestamp,
			Date.parse("2026-01-01T00:00:00Z"),
		);
		assert.equal(Service.state.explicit, false);
		assert.ok(Events.includes("downloaded"));
	});
	Check("asks update:_getInitialState with no parameters", () => {
		const First = Calls[0];
		assert.equal(First.Channel, "MountainIPCInvoke");
		assert.equal(First.Method, "update:_getInitialState");
		assert.deepEqual(First.Params, []);
	});
	Service.dispose();
}

// An idle initial state leaves the service idle.
{
	Handler = async () => ({ type: "idle", updateType: 1 });
	const { Service, Events } = await Construct();
	Check("stays idle when the cache holds no newer installer", () => {
		assert.equal(Service.state.type, "idle");
		assert.equal(Service.state.updateType, 1);
		assert.equal(Service.state.notAvailable, undefined);
		assert.deepEqual(Events, []);
	});
	Service.dispose();
}

// Check for updates.
{
	Handler = async (Method) => {
		if (Method === "update:checkForUpdates") {
			return {
				canInstall: true,
				type: "available for download",
				update: {
					productVersion: "1.3.0",
					timestamp: "2026-02-01T00:00:00Z",
					url: "https://example.invalid/1.3.0",
					version: "v1.3.0",
				},
			};
		}
		return { type: "idle", updateType: 1 };
	};
	const { Service, Events } = await Construct();
	await Service.checkForUpdates(true);
	Check("maps a newer release to available for download", () => {
		assert.equal(Service.state.type, "available for download");
		assert.equal(Service.state.update.version, "v1.3.0");
		assert.equal(Service.state.canInstall, true);
		assert.deepEqual(Events, [
			"checking for updates",
			"available for download",
		]);
	});
	Check("asks update:checkForUpdates with no parameters", () => {
		const Last = Calls.at(-1);
		assert.equal(Last.Method, "update:checkForUpdates");
		assert.deepEqual(Last.Params, []);
	});

	Handler = async () => ({ notAvailable: true, type: "idle", updateType: 1 });
	await Service.checkForUpdates(true);
	Check("maps notAvailable to idle notAvailable", () => {
		assert.equal(Service.state.type, "idle");
		assert.equal(Service.state.notAvailable, true);
		assert.equal(Service.state.error, undefined);
	});

	Handler = async () => ({
		error: "update: release feed answered 503",
		type: "idle",
		updateType: 1,
	});
	await Service.checkForUpdates(true);
	Check("reports a feed failure in Idle without claiming up-to-date", () => {
		assert.equal(Service.state.type, "idle");
		assert.equal(Service.state.error, "update: release feed answered 503");
		assert.notEqual(Service.state.notAvailable, true);
	});

	Handler = async () => {
		throw new Error("network down");
	};
	await Service.checkForUpdates(true);
	Check("reports a thrown invoke failure in Idle", () => {
		assert.equal(Service.state.type, "idle");
		assert.equal(Service.state.error, "network down");
		assert.notEqual(Service.state.notAvailable, true);
	});
	Service.dispose();
}

// Automatic check respects update.mode; an explicit check always asks.
for (const Mode of ["none", "manual"]) {
	Handler = async (Method) => {
		if (Method === "update:checkForUpdates") {
			return {
				canInstall: true,
				type: "available for download",
				update: { productVersion: "9.0.0", version: "v9.0.0" },
			};
		}
		return { type: "idle", updateType: 1 };
	};
	const { Service } = await Construct(Mode);
	const Before = Calls.length;
	await Service.checkForUpdates(false);
	Check(`automatic check is skipped when update.mode is ${Mode}`, () => {
		assert.equal(Calls.length, Before);
		assert.equal(Service.state.type, "idle");
		assert.equal(Service.state.notAvailable, true);
	});
	await Service.checkForUpdates(true);
	Check(
		`explicit check still asks Mountain when update.mode is ${Mode}`,
		() => {
			assert.equal(Calls.length, Before + 1);
			assert.equal(Service.state.type, "available for download");
			assert.equal(Service.state.update.version, "v9.0.0");
		},
	);
	Service.dispose();
}

// Download.
{
	const Update = {
		path: "C:/cache/Land-1.3.0.exe",
		productVersion: "1.3.0",
		version: "v1.3.0",
	};
	Handler = async (Method) => {
		if (Method === "update:checkForUpdates") {
			return {
				canInstall: true,
				type: "available for download",
				update: Update,
			};
		}
		if (Method === "update:downloadUpdate") {
			return {
				explicit: true,
				overwrite: false,
				type: "downloaded",
				update: Update,
			};
		}
		return { type: "idle", updateType: 1 };
	};
	const { Service, Events } = await Construct();
	await Service.checkForUpdates(true);
	Events.length = 0;
	await Service.downloadUpdate(true);
	Check(
		"maps a completed download to downloaded with the cached path",
		() => {
			assert.equal(Service.state.type, "downloaded");
			assert.equal(Service.state.update.path, "C:/cache/Land-1.3.0.exe");
			assert.equal(Service.state.explicit, true);
			assert.equal(Service.state.overwrite, false);
			assert.deepEqual(Events, ["downloading", "downloaded"]);
		},
	);
	Check("asks update:downloadUpdate with no parameters", () => {
		const Last = Calls.at(-1);
		assert.equal(Last.Method, "update:downloadUpdate");
		assert.deepEqual(Last.Params, []);
	});

	Handler = async () => ({
		error: "update: downloaded Land.exe has 10 byte(s), release declares 4096",
		type: "idle",
		updateType: 1,
	});
	await Service.downloadUpdate(true);
	Check("reports a size/sidecar refusal from download in Idle", () => {
		assert.equal(Service.state.type, "idle");
		assert.match(Service.state.error, /release declares 4096/);
		assert.notEqual(Service.state.notAvailable, true);
	});

	Handler = async () => {
		throw new Error("download exploded");
	};
	await Service.downloadUpdate(true);
	Check("reports a thrown download failure in Idle", () => {
		assert.equal(Service.state.type, "idle");
		assert.equal(Service.state.error, "download exploded");
	});
	Service.dispose();
}

// Apply, quit-and-install and specific package.
{
	const Update = {
		path: "C:/cache/Land-1.3.0.exe",
		productVersion: "1.3.0",
		version: "v1.3.0",
	};
	Handler = async (Method) => {
		if (Method === "update:checkForUpdates") {
			return {
				canInstall: true,
				type: "available for download",
				update: Update,
			};
		}
		if (Method === "update:downloadUpdate") {
			return {
				explicit: true,
				overwrite: false,
				type: "downloaded",
				update: Update,
			};
		}
		if (Method === "update:applyUpdate") {
			return { applied: true, packagePath: Update.path };
		}
		if (Method === "update:quitAndInstall") {
			return { applied: true, packagePath: Update.path, quitting: true };
		}
		if (Method === "update:_applySpecificUpdate") {
			return { applied: true, packagePath: "C:/cache/Land-1.3.0.exe" };
		}
		if (Method === "update:isLatestVersion") return true;
		return {};
	};
	const { Service, Events } = await Construct();
	await Service.checkForUpdates(true);
	await Service.downloadUpdate(true);
	Events.length = 0;
	await Service.applyUpdate();
	Check("applyUpdate moves to Ready only after { applied: true }", () => {
		assert.equal(Service.state.type, "ready");
		assert.equal(Service.state.update.version, "v1.3.0");
		assert.equal(Service.state.explicit, true);
		assert.equal(Service.state.overwrite, false);
		assert.deepEqual(Events, ["updating", "ready"]);
	});
	Check("asks update:applyUpdate with no parameters", () => {
		const Call = Calls.find((Each) => Each.Method === "update:applyUpdate");
		assert.ok(Call);
		assert.deepEqual(Call.Params, []);
	});

	Events.length = 0;
	await Service.quitAndInstall();
	Check(
		"quitAndInstall moves to Restarting only after { applied, quitting }",
		() => {
			assert.equal(Service.state.type, "restarting");
			assert.equal(Service.state.update.version, "v1.3.0");
			assert.deepEqual(Events, ["restarting"]);
		},
	);
	Check("asks update:quitAndInstall with no parameters", () => {
		const Call = Calls.find(
			(Each) => Each.Method === "update:quitAndInstall",
		);
		assert.ok(Call);
		assert.deepEqual(Call.Params, []);
	});

	{
		const Answer = await Service.isLatestVersion();
		assert.equal(Answer, true);
		Check("isLatestVersion returns true from the host", () => {
			assert.equal(Answer, true);
		});
	}
	Handler = async () => {
		throw new Error("offline");
	};
	{
		const Answer = await Service.isLatestVersion();
		Check("isLatestVersion returns undefined when the host fails", () => {
			assert.equal(Answer, undefined);
		});
	}

	Handler = async (Method) => {
		if (Method === "update:_applySpecificUpdate") {
			return { applied: true, packagePath: "C:/cache/Land-1.3.0.exe" };
		}
		return {};
	};
	await Service._applySpecificUpdate("C:/cache/Land-1.3.0.exe");
	Check("_applySpecificUpdate sends the chosen path in slot 0", () => {
		const Call = Calls.find(
			(Each) => Each.Method === "update:_applySpecificUpdate",
		);
		assert.ok(Call);
		assert.deepEqual(Call.Params, ["C:/cache/Land-1.3.0.exe"]);
	});

	Handler = async (Method) => {
		if (Method === "update:applyUpdate") {
			return {
				applied: false,
				error: "update: cached installer is not newer",
			};
		}
		if (Method === "update:quitAndInstall") {
			return { applied: true, error: "exit vetoed", quitting: false };
		}
		if (Method === "update:_applySpecificUpdate") {
			return {
				applied: false,
				error: "update: C:/Windows/System32/evil.exe is outside the update cache",
			};
		}
		return {};
	};
	await Service.applyUpdate();
	Check("applyUpdate refusal lands in Idle with the host error", () => {
		assert.equal(Service.state.type, "idle");
		assert.equal(
			Service.state.error,
			"update: cached installer is not newer",
		);
	});
	await Service.quitAndInstall();
	Check("quitAndInstall refusal lands in Idle with the host error", () => {
		assert.equal(Service.state.type, "idle");
		assert.equal(Service.state.error, "exit vetoed");
	});
	await assert.rejects(
		() => Service._applySpecificUpdate("C:/Windows/System32/evil.exe"),
		/outside the update cache/,
	);
	Check(
		"_applySpecificUpdate refusal is rethrown and surfaced in Idle",
		() => {
			assert.equal(Service.state.type, "idle");
			assert.match(Service.state.error, /outside the update cache/);
		},
	);

	Handler = async () => ({});
	await Service.applyUpdate();
	Check("applyUpdate without confirmation does not claim Ready", () => {
		assert.equal(Service.state.type, "idle");
		assert.equal(
			Service.state.error,
			"Mountain did not confirm the update was applied",
		);
	});
	await assert.rejects(
		() => Service._applySpecificUpdate("C:/cache/Land-1.3.0.exe"),
		/Mountain did not apply the specific update/,
	);
	Check("_applySpecificUpdate without confirmation rejects", () => {});

	Handler = async () => {
		throw new Error("host refused");
	};
	await Service.setInternalOrg("example");
	await Service.setEarlyStagingDefault(true);
	Check("setInternalOrg and setEarlyStagingDefault stay best-effort", () => {
		assert.ok(
			Calls.some((Each) => Each.Method === "update:setInternalOrg"),
		);
		assert.ok(
			Calls.some(
				(Each) => Each.Method === "update:setEarlyStagingDefault",
			),
		);
	});
	Service.dispose();
}

// Every wire method the provider can emit names a Mountain update handler.
Check("provider emits only the nine Mountain update wire methods", () => {
	const Emitted = [...new Set(Calls.map((Each) => Each.Method))].sort();
	assert.deepEqual(Emitted, [
		"update:_applySpecificUpdate",
		"update:_getInitialState",
		"update:applyUpdate",
		"update:checkForUpdates",
		"update:downloadUpdate",
		"update:isLatestVersion",
		"update:quitAndInstall",
		"update:setEarlyStagingDefault",
		"update:setInternalOrg",
	]);
});

// Missing host: explicit errors, never "up to date".
{
	const SavedHost = globalThis.__LAND_HOST__;
	const SavedInvoke = globalThis.__LAND_HOST_INVOKE__;
	const SavedSetTimeout = globalThis.setTimeout;
	const PendingTimers = [];
	delete globalThis.__LAND_HOST__;
	delete globalThis.__LAND_HOST_INVOKE__;
	globalThis.setTimeout = (Callback) => {
		PendingTimers.push(Callback);
		return 0;
	};
	const Service = new Provider.MountainUpdateService(MakeConfiguration());
	globalThis.setTimeout = SavedSetTimeout;
	await Service.checkForUpdates(true);
	Check("missing host reports an explicit error, not up-to-date", () => {
		assert.equal(Service.state.type, "idle");
		assert.equal(
			Service.state.error,
			"Mountain IPC unavailable for update:checkForUpdates",
		);
		assert.notEqual(Service.state.notAvailable, true);
	});
	const Latest = await Service.isLatestVersion();
	Check("missing host makes isLatestVersion undefined", () => {
		assert.equal(Latest, undefined);
	});
	Check("initial-state restore retries while the host is absent", () => {
		assert.ok(PendingTimers.length >= 1);
	});
	Service.dispose();
	globalThis.__LAND_HOST__ = SavedHost;
	if (SavedInvoke !== undefined)
		globalThis.__LAND_HOST_INVOKE__ = SavedInvoke;
}

// Fallback invoke global.
{
	delete globalThis.__LAND_HOST__;
	const FallbackCalls = [];
	globalThis.__LAND_HOST_INVOKE__ = async (Channel, Payload) => {
		FallbackCalls.push({ Channel, Method: Payload.method });
		if (Payload.method === "update:_getInitialState") {
			return { type: "idle", updateType: 1 };
		}
		if (Payload.method === "update:checkForUpdates") {
			return { notAvailable: true, type: "idle", updateType: 1 };
		}
		return {};
	};
	const Service = new Provider.MountainUpdateService(MakeConfiguration());
	await Flush();
	await Flush();
	await Service.checkForUpdates(true);
	Check(
		"falls back to __LAND_HOST_INVOKE__ when __LAND_HOST__ is absent",
		() => {
			assert.ok(
				FallbackCalls.some(
					(Each) => Each.Method === "update:_getInitialState",
				),
			);
			assert.ok(
				FallbackCalls.some(
					(Each) => Each.Method === "update:checkForUpdates",
				),
			);
			assert.equal(Service.state.notAvailable, true);
		},
	);
	Service.dispose();
	delete globalThis.__LAND_HOST_INVOKE__;
	InstallHost();
}

fs.rmSync(Temp, { force: true, recursive: true });

console.log(`update-service.selftest: ${Passed} checks passed`);
