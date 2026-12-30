// Authored static wiring selftest for accounts/auth, settings sync and update
// delivery sources. It reads the pinned upstream manifests and sources, the
// Rest product/policy and the Mountain handlers; it builds nothing and touches
// no network. Compiled-target checks are skipped when the Rest tree is absent.
//
// Run: node Element/Rest/Test/Accounts/accounts-auth-sync.selftest.mjs

import assert from "node:assert/strict";
import fs from "node:fs";
import { createRequire } from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";

const Here = path.dirname(fileURLToPath(import.meta.url));
const Root = path.resolve(Here, "../../../..");
const Read = (Relative) => fs.readFileSync(path.join(Root, Relative), "utf8");
const ReadJSON = (Relative) => JSON.parse(Read(Relative));
const Exists = (Relative) => fs.existsSync(path.join(Root, Relative));

let Passed = 0;
let Skipped = 0;
function Check(Name, Function) {
	Function();
	Passed += 1;
	console.log(`  ok ${Name}`);
}
function Skip(Name, Why) {
	Skipped += 1;
	console.log(`  skip ${Name} (${Why})`);
}

const CompiledRoot = "Element/Rest/Target/Microsoft/VSCode";
const Compiled = Exists(
	`${CompiledRoot}/out/vs/workbench/api/common/extHostAuthentication.js`,
);

// --- GitHub authentication provider manifest and product proposals ---------

const GitHubManifest = ReadJSON(
	"Dependency/Microsoft/Dependency/Editor/extensions/github-authentication/package.json",
);
const Product = ReadJSON("Element/Sky/Public/product.json");

Check("GitHub auth manifest contributes the github providers", () => {
	assert.equal(GitHubManifest.name, "github-authentication");
	assert.deepEqual(
		GitHubManifest.contributes.authentication.map(
			(Each) => Each.ID ?? Each.id,
		),
		["github", "github-enterprise"],
	);
	assert.equal(GitHubManifest.main, "./out/extension.js");
	assert.equal(GitHubManifest.browser, "./dist/browser/extension.js");
	assert.deepEqual(GitHubManifest.activationEvents, []);
});

Check("product.json grants every GitHub auth enabled API proposal", () => {
	const Granted = new Set(
		Product.extensionEnabledApiProposals["vscode.github-authentication"] ??
			[],
	);
	assert.ok(GitHubManifest.enabledApiProposals.length >= 5);
	for (const Proposal of GitHubManifest.enabledApiProposals) {
		assert.ok(
			Granted.has(Proposal),
			`product.json is missing GitHub auth proposal ${Proposal}`,
		);
	}
});

Check(
	"fiddee URI scheme selects the device-code or PAT flow, not the URI callback",
	() => {
		// `isSupportedClient` in the extension accepts only vscode* schemes and
		// vscode.dev/github.dev authorities. With an unsupported client, only flows
		// with `supportsUnsupportedClients` survive: DeviceCodeFlow and PatFlow.
		assert.equal(Product.urlProtocol, "fiddee");
		assert.ok(
			![
				"vscode",
				"vscode-insiders",
				"vscode-exploration",
				"vscode-agents",
				"vscode-agents-insiders",
				"vscode-agents-exploration",
				"vscode-wsl",
			].includes(Product.urlProtocol),
		);
		const Flows = Read(
			"Dependency/Microsoft/Dependency/Editor/extensions/github-authentication/src/flows.ts",
		);
		assert.match(Flows, /class DeviceCodeFlow/);
		assert.match(Flows, /class PatFlow/);
		assert.match(Flows, /preferDeviceCodeFlow/);
	},
);

Check(
	"disable policy witnesses neither auth nor sync nor update modules",
	() => {
		const Witness = new Set(
			[
				...Read(
					"Element/Rest/Configuration/Source/Disable/Policy.rs",
				).matchAll(/Module:"([^"]+)"/g),
			].map((Each) => Each[1]),
		);
		for (const Module of [
			"workbench/contrib/userDataSync/browser/userDataSync.contribution.js",
			"workbench/contrib/update/browser/update.contribution.js",
			"workbench/api/common/extHostAuthentication.js",
			"workbench/api/browser/mainThreadAuthentication.js",
		]) {
			assert.ok(
				!Witness.has(Module),
				`${Module} must not be a disable witness`,
			);
		}
	},
);

// --- GitHub auth compiled target and runtime closure -----------------------

if (Compiled) {
	const ExtensionRoot = `${CompiledRoot}/extensions/github-authentication`;

	Check(
		"compiled GitHub auth ships the per-file main and browser bundle",
		() => {
			for (const Relative of [
				"out/extension.js",
				"out/github.js",
				"out/githubEnterprise.js",
				"out/githubServer.js",
				"out/flows.js",
				"out/common/experimentationService.js",
				"out/node/authServer.js",
				"out/browser/authServer.js",
				"dist/browser/extension.js",
			]) {
				const Target = `${ExtensionRoot}/${Relative}`;
				assert.ok(Exists(Target), `${Target} must be compiled`);
				assert.ok(
					fs.statSync(path.join(Root, Target)).size > 0,
					`${Target} must not be empty`,
				);
			}
			const Entry = Read(`${ExtensionRoot}/out/extension.js`);
			assert.match(
				Entry,
				/registerAuthenticationProvider\("github", "GitHub"/,
			);
			assert.match(Entry, /registerUriHandler/);
		},
	);

	Check("staged GitHub auth runtime closure resolves", () => {
		const RequireFromExtension = createRequire(
			path.join(Root, ExtensionRoot, "out/extension.js"),
		);
		const Tas = RequireFromExtension.resolve("vscode-tas-client");
		const Telemetry = RequireFromExtension.resolve(
			"@vscode/extension-telemetry",
		);
		assert.ok(fs.existsSync(Tas));
		assert.ok(fs.existsSync(Telemetry));
		const TasVersion = JSON.parse(
			fs.readFileSync(
				path.join(
					ExtensionRoot,
					"node_modules/vscode-tas-client/package.json",
				),
				"utf8",
			),
		).version;
		const TelemetryVersion = JSON.parse(
			fs.readFileSync(
				path.join(
					ExtensionRoot,
					"node_modules/@vscode/extension-telemetry/package.json",
				),
				"utf8",
			),
		).version;
		assert.equal(TasVersion, "0.3.3");
		assert.equal(TelemetryVersion, "0.9.9");
	});

	Check(
		"Mountain has an authentication effect for every ext-host main-thread call",
		() => {
			const Called = [
				...new Set(
					[
						...Read(
							`${CompiledRoot}/out/vs/workbench/api/common/extHostAuthentication.js`,
						).matchAll(/_proxy\.\$([A-Za-z0-9_]+)\(/g),
					].map((Match) => Match[1]),
				),
			].sort();
			assert.ok(
				Called.length >= 13,
				`expected >= 13 calls, got ${Called.length}`,
			);
			const Arms = new Set(
				[
					...Read(
						"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Authentication/CreateEffect.rs",
					).matchAll(/^\t\t"([A-Za-z0-9_.]+)"\s*(?:\||=>)/gm),
				].map((Match) => Match[1]),
			);
			for (const Method of Called) {
				assert.ok(
					Arms.has(Method),
					`Mountain is missing an Authentication effect arm for ${Method}`,
				);
			}
			for (const Method of [
				"registerAuthenticationProvider",
				"unregisterAuthenticationProvider",
				"sendDidChangeSessions",
				"showContinueNotification",
				"waitForUriHandler",
			]) {
				assert.ok(Arms.has(Method));
			}
			assert.ok(
				Exists(
					`${CompiledRoot}/out/vs/workbench/api/browser/mainThreadAuthentication.js`,
				),
			);
			assert.ok(
				Exists(
					`${CompiledRoot}/out/vs/workbench/contrib/userDataSync/browser/userDataSync.contribution.js`,
				),
			);
			assert.ok(
				Exists(
					`${CompiledRoot}/out/vs/workbench/contrib/update/browser/update.contribution.js`,
				),
			);
		},
	);
} else {
	Skip("compiled GitHub auth checks", "Rest target tree is absent");
}

// --- Microsoft authentication, Copilot and test-extension decisions --------

const MicrosoftManifest = ReadJSON(
	"Dependency/Microsoft/Dependency/Editor/extensions/microsoft-authentication/package.json",
);
const CopilotManifest = ReadJSON(
	"Dependency/Microsoft/Dependency/Editor/extensions/copilot/package.json",
);
const RestManifest = ReadJSON("Element/Rest/package.json");
const BuiltInDecisions = Read(
	"Element/Rest/Configuration/Source/Exclude/BuiltIn.rs",
);
const TestOnlyPolicy = Read(
	"Element/Common/Configuration/Source/Domain/Probe/Extensions/ExtensionScan/Deny/TestOnlyExtensions.rs",
);
const AzureDependencies = Object.keys(MicrosoftManifest.dependencies)
	.filter((Name) => Name.startsWith("@azure/"))
	.sort();
if (
	!AzureDependencies.every((Name) =>
		Exists(`Element/Rest/node_modules/${Name}/package.json`),
	)
) {
	Check(
		"Microsoft auth stays excluded while its Azure closure is absent",
		() => {
			assert.deepEqual(AzureDependencies, [
				"@azure/ms-rest-azure-env",
				"@azure/msal-node",
				"@azure/msal-node-extensions",
				"@azure/msal-node-runtime",
			]);
			for (const Name of AzureDependencies) {
				assert.ok(
					!(Name in RestManifest.dependencies),
					`${Name} must not be declared in Rest while the closure is not installed`,
				);
			}
			assert.match(
				BuiltInDecisions,
				/"microsoft-authentication",\s*Decision::Blocked\s*\{[\s\S]*?@azure\/msal-node/,
				"microsoft-authentication must carry a typed Blocked decision naming the Azure MSAL closure",
			);
			assert.ok(
				!("vscode.microsoft-authentication" in Product.extensionEnabledApiProposals),
				"product.json must not grant proposals to the unshipped Microsoft auth extension",
			);
			assert.match(
				MicrosoftManifest.dependencies["vscode-tas-client"],
				/\^0\.1\.84/,
			);
			assert.equal(
				MicrosoftManifest.dependencies["@azure/msal-node"],
				"~5.4.3",
			);
			assert.equal(
				MicrosoftManifest.dependencies["@azure/msal-node-extensions"],
				"~5.3.2",
			);
			assert.equal(
				MicrosoftManifest.dependencies["@azure/msal-node-runtime"],
				"^0.20.0",
			);
			assert.equal(
				MicrosoftManifest.dependencies["@azure/ms-rest-azure-env"],
				"^2.0.0",
			);
		},
	);
} else {
	Skip("Microsoft auth exclusion check", "Azure closure is installed");
}

Check("copilot stays an unshipped proprietary bundled build", () => {
	assert.equal(CopilotManifest.name, "copilot-chat");
	assert.match(
		BuiltInDecisions,
		/"copilot",\s*Decision::Proprietary/,
		"copilot must carry a typed Proprietary decision",
	);
	assert.equal(
		Product.defaultChatAgent,
		undefined,
		"product.json must not advertise a default chat agent without a shipped chat extension",
	);
	assert.ok(
		!("github.copilot-chat" in Product.extensionEnabledApiProposals),
		"product.json must not grant proposals to the unshipped copilot extension",
	);
});

Check("the three upstream test extensions are test-only and unshipped", () => {
	for (const Name of [
		"vscode-api-tests",
		"vscode-colorize-tests",
		"vscode-colorize-perf-tests",
	]) {
		assert.match(
			BuiltInDecisions,
			new RegExp(`"${Name}",\\s*Decision::TestOnly`),
			`${Name} must carry a typed TestOnly decision`,
		);
		assert.ok(
			!(`vscode.${Name}` in Product.extensionEnabledApiProposals),
			`product.json must not grant proposals to ${Name}`,
		);
	}
	assert.ok(
		Product.extensionEnabledApiProposals["vscode.vscode-test-resolver"],
		"the staged test resolver keeps its grant so the Test switch can admit it",
	);
});

Check("test-only policy names pinned upstream test directories only", () => {
	for (const Name of [
		"vscode-api-tests",
		"vscode-test-resolver",
		"vscode-colorize-tests",
		"vscode-colorize-perf-tests",
	]) {
		assert.ok(
			TestOnlyPolicy.includes(`"${Name}"`),
			`TestOnlyExtensions must name ${Name}`,
		);
		assert.ok(
			Exists(
				`Dependency/Microsoft/Dependency/Editor/extensions/${Name}/package.json`,
			),
			`${Name} must be a pinned upstream extension directory`,
		);
	}
	assert.ok(
		!TestOnlyPolicy.includes("vscode-notebook-tests"),
		"TestOnlyExtensions must not name an absent upstream directory",
	);
});

// --- Settings sync: honest no-provider answers, no fake success ------------

const SyncRust = Read(
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/UserData/UserDataSync.rs",
);
const UpstreamSync = Read(
	"Dependency/Microsoft/Dependency/Editor/src/vs/platform/userDataSync/common/userDataSyncServiceIpc.ts",
);
const UpstreamSyncTypes = Read(
	"Dependency/Microsoft/Dependency/Editor/src/vs/platform/userDataSync/common/userDataSync.ts",
);

Check(
	"settings sync reports the truthful idle/no-account/no-data state",
	() => {
		assert.match(
			UpstreamSyncTypes,
			/export const enum SyncStatus\s*\{[\s\S]*?Idle = 'idle'/,
		);
		assert.match(
			SyncRust,
			/"userDataSync:_getInitialData"\s*=>\s*Some\(Ok\(json!\(\["idle", \[\], null\]\)\)\)/,
		);
		assert.match(
			SyncRust,
			/"userDataSync:hasPreviouslySynced"\s*\|\s*"userDataSync:hasLocalData"\s*=>\s*\{?\s*Some\(Ok\(json!\(false\)\)\)/,
		);
		assert.match(
			SyncRust,
			/"userDataSyncAccount:_getInitialData"\s*=>\s*Some\(Ok\(Value::Null\)\)/,
		);
		assert.match(
			SyncRust,
			/"userDataSyncMachines:getMachines"\s*=>\s*Some\(Ok\(json!\(\[\]\)\)\)/,
		);
	},
);

Check(
	"every upstream userDataSync channel method is answered or refused",
	() => {
		const Methods = [
			...new Set(
				[...UpstreamSync.matchAll(/case '([A-Za-z0-9_]+)':/g)].map(
					(Match) => Match[1],
				),
			),
		].filter((Name) => Name !== "_call" && Name !== "call");
		for (const Method of [
			"_getInitialData",
			"reset",
			"resetRemote",
			"resetLocal",
			"hasPreviouslySynced",
			"hasLocalData",
			"resolveContent",
			"accept",
			"replace",
			"cleanUpRemoteData",
			"getRemoteActivityData",
			"extractActivityData",
			"createManualSyncTask",
		]) {
			assert.ok(
				Methods.includes(Method),
				`upstream no longer declares ${Method}`,
			);
			assert.ok(
				SyncRust.includes(`"userDataSync:${Method}"`),
				`Mountain does not route userDataSync:${Method}`,
			);
		}
		for (const Method of [
			"accept",
			"replace",
			"reset",
			"resetRemote",
			"resetLocal",
			"cleanUpRemoteData",
			"getRemoteActivityData",
			"extractActivityData",
			"createManualSyncTask",
		]) {
			assert.match(
				SyncRust,
				new RegExp(
					`"userDataSync:${Method}"\\s*=>\\s*(?:\\{\\s*)?Refuse\\("${Method}"\\)`,
				),
				`userDataSync:${Method} must be refused, not acknowledged`,
			);
		}
		for (const Method of [
			"userDataSyncAccount:updateAccount",
			"userDataSyncStoreManagement:switch",
			"userDataSyncStoreManagement:getPreviousUserDataSyncStore",
			"userDataAutoSync:triggerSync",
			"userDataAutoSync:turnOn",
			"userDataSync:turnOn",
			"userDataSync:pull",
			"userDataSyncMachines:addCurrentMachine",
			"userDataSyncMachines:removeCurrentMachine",
			"userDataSyncMachines:renameMachine",
			"userDataSyncMachines:setEnablements",
		]) {
			assert.ok(
				SyncRust.includes(`"${Method}"`),
				`Mountain does not route ${Method}`,
			);
		}
	},
);

Check(
	"settings sync reads are truthful and stop/turnOff stay idempotent no-ops",
	() => {
		for (const Method of [
			"userDataSync:stop",
			"userDataSync:turnOff",
			"userDataAutoSync:turnOff",
		]) {
			assert.match(
				SyncRust,
				new RegExp(`"${Method}"`),
				`${Method} must be routed`,
			);
		}
		assert.match(
			SyncRust,
			/"userDataSync:stop"\s*\|\s*"userDataSync:turnOff"\s*=>\s*\{?\s*Some\(Ok\(Value::Null\)\)/,
		);
		assert.match(
			SyncRust,
			/"userDataAutoSync:turnOff"\s*=>\s*Some\(Ok\(Value::Null\)\)/,
		);
		assert.match(
			SyncRust,
			/"userDataAutoSync:turnOn"\s*=>\s*Refuse\("turnOn"\)/,
		);
		assert.match(
			SyncRust,
			/"userDataAutoSync:triggerSync"\s*=>\s*Some\(Ok\(Value::Null\)\)/,
			"triggerSync must be a disabled no-op, not an unhandled rejection",
		);
		assert.match(
			SyncRust,
			/"userDataSyncMachines:getMachines"\s*=>\s*Some\(Ok\(json!\(\[\]\)\)\)/,
		);
	},
);

console.log(
	`accounts-auth-sync.selftest: ${Passed} checks passed${Skipped ? `, ${Skipped} skipped` : ""}`,
);
