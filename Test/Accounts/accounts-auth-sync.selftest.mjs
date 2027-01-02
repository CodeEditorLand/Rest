// Classification (task-160): cross-package integration selftest: mixes build/asset contract checks (pinned upstream manifests, product.json, pnpm lockfile, compiled extension bundles) with source-wiring checks over Mountain/Common/Wind/Maintain/Sky owners. Keep the source-wiring checks until each owner has an equivalent behavior/import test.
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
					"Element/Common/Configuration/Source/Disable/Policy.rs",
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

	Check("staged Microsoft auth extension and its closure resolve", () => {
		const ExtensionRoot = `${CompiledRoot}/extensions/microsoft-authentication`;
		for (const Relative of ["package.json", "out/extension.js"]) {
			const Target = `${ExtensionRoot}/${Relative}`;
			assert.ok(Exists(Target), `${Target} must be staged`);
			assert.ok(
				fs.statSync(path.join(Root, Target)).size > 0,
				`${Target} must not be empty`,
			);
		}
		const Entry = Read(`${ExtensionRoot}/out/extension.js`);
		assert.match(
			Entry,
			/registerAuthenticationProvider\(\s*["']microsoft["']/,
		);
		assert.match(
			Entry,
			/registerAuthenticationProvider\(\s*["']microsoft-sovereign-cloud["']/,
		);
		const RequireFromExtension = createRequire(
			path.join(Root, ExtensionRoot, "out/extension.js"),
		);
		for (const Name of [
			"@azure/ms-rest-azure-env",
			"@azure/msal-node",
			"@azure/msal-node-extensions",
			"@azure/msal-node-runtime",
			"vscode-tas-client",
			"@vscode/extension-telemetry",
		]) {
			const Resolved = RequireFromExtension.resolve(Name);
			assert.ok(
				fs.existsSync(Resolved),
				`${Name} must resolve from the staged extension closure: ${Resolved}`,
			);
		}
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
const WorkspaceManifest = Read("pnpm-workspace.yaml");
const Lockfile = Read("pnpm-lock.yaml");
const BuiltInDecisions = Read(
	"Element/Rest/Configuration/Source/Exclude/BuiltIn.rs",
);
const TestOnlyPolicy = Read(
	"Element/Common/Configuration/Source/Domain/Probe/Extensions/ExtensionScan/Deny/TestOnlyExtensions.rs",
);
const AzureDependencies = Object.keys(MicrosoftManifest.dependencies)
	.filter((Name) => Name.startsWith("@azure/"))
	.sort();
const AzurePins = {
	"@azure/ms-rest-azure-env": "2.0.0",
	"@azure/msal-node": "5.4.3",
	"@azure/msal-node-extensions": "5.3.2",
	"@azure/msal-node-runtime": "0.20.1",
};
const KeytarMock =
	"Dependency/Microsoft/Dependency/Editor/extensions/microsoft-authentication/packageMocks/keytar";

Check("Microsoft auth ships with its pinned Azure MSAL closure", () => {
	assert.deepEqual(AzureDependencies, [
		"@azure/ms-rest-azure-env",
		"@azure/msal-node",
		"@azure/msal-node-extensions",
		"@azure/msal-node-runtime",
	]);
	assert.match(
		MicrosoftManifest.dependencies["vscode-tas-client"],
		/\^0\.1\.84/,
	);
	assert.equal(MicrosoftManifest.dependencies["@azure/msal-node"], "~5.4.3");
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
	assert.match(
		MicrosoftManifest.dependencies["@vscode/extension-telemetry"],
		/\^0\.9\.8/,
	);
	for (const [Name, Version] of Object.entries(AzurePins)) {
		assert.equal(
			RestManifest.dependencies[Name],
			Version,
			`${Name} must be pinned in Element/Rest/package.json to the upstream-resolved ${Version}`,
		);
	}
	assert.equal(
		RestManifest.dependencies["@vscode/extension-telemetry"],
		"0.9.9",
		"the installed 0.9.x telemetry reporter serves the built-ins' ^0.9.8 default import",
	);
	assert.equal(
		RestManifest.dependencies["vscode-tas-client"],
		"0.3.3",
		"the installed tas client is the shared workspace version github-authentication also stages",
	);
	assert.ok(
		Exists(`${KeytarMock}/package.json`),
		"the pinned upstream keytar package mock must exist",
	);
	assert.ok(
		WorkspaceManifest.includes(
			`"@azure/msal-node-extensions@5.3.2>keytar": "file:${KeytarMock}"`,
		),
		"pnpm-workspace.yaml must override msal-node-extensions' keytar with the upstream package mock",
	);
	for (const Name of [
		"@azure/msal-node-extensions",
		"@azure/msal-node-runtime",
	]) {
		assert.ok(
			WorkspaceManifest.includes(`"${Name}": true`),
			`pnpm-workspace.yaml allowBuilds must admit ${Name} for its native binary build`,
		);
	}
	assert.doesNotMatch(
		BuiltInDecisions,
		/"microsoft-authentication"/,
		"microsoft-authentication must not carry an omission decision once its closure is pinned",
	);
});

Check("pnpm lockfile records the pinned Azure MSAL closure", () => {
	const RestImporterStart = Lockfile.indexOf("\n  Element/Rest:\n");
	const RestImporterEnd = Lockfile.indexOf("\n  Element/Sky:\n");
	assert.ok(
		RestImporterStart >= 0 && RestImporterEnd > RestImporterStart,
		"pnpm-lock.yaml must contain the Element/Rest importer block",
	);
	const Importer = Lockfile.slice(RestImporterStart, RestImporterEnd);
	for (const [Name, Version] of Object.entries(AzurePins)) {
		const EscapedName = Name.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
		const EscapedVersion = Version.replace(/\./g, "\\.");
		assert.match(
			Importer,
			new RegExp(
				`'${EscapedName}':\\n\\s+specifier: ${EscapedVersion}\\n\\s+version: ${EscapedVersion}`,
			),
			`pnpm-lock.yaml Element/Rest importer must record ${Name}@${Version} (run pnpm install)`,
		);
	}
	const PackagesStart = Lockfile.lastIndexOf("\npackages:\n");
	const SnapshotsStart = Lockfile.lastIndexOf("\nsnapshots:\n");
	assert.ok(
		PackagesStart >= 0 && SnapshotsStart > PackagesStart,
		"pnpm-lock.yaml must contain the workspace packages and snapshots sections",
	);
	const Packages = Lockfile.slice(PackagesStart, SnapshotsStart);
	const Snapshots = Lockfile.slice(SnapshotsStart);
	for (const Key of [
		"@azure/ms-rest-azure-env@2.0.0",
		"@azure/msal-node@5.4.3",
		"@azure/msal-node-extensions@5.3.2",
		"@azure/msal-node-runtime@0.20.1",
		"@azure/msal-common@16.11.1",
		"@azure/msal-common@16.11.3",
		"jsonwebtoken@9.0.2",
	]) {
		assert.ok(
			Packages.includes(`'${Key}`),
			`pnpm-lock.yaml packages must record ${Key} (run pnpm install)`,
		);
		assert.ok(
			Snapshots.includes(`'${Key}`),
			`pnpm-lock.yaml snapshots must record ${Key} (run pnpm install)`,
		);
	}
	assert.ok(
		Lockfile.includes(
			`'@azure/msal-node-extensions@5.3.2>keytar': file:${KeytarMock}`,
		),
		"pnpm-lock.yaml overrides must record the upstream keytar package mock",
	);
	assert.ok(
		Snapshots.includes(`keytar: file:${KeytarMock}`),
		"pnpm-lock.yaml must resolve msal-node-extensions' keytar to the upstream package mock",
	);
});

Check(
	"Microsoft auth manifest contributes both providers and the setting",
	() => {
		assert.equal(MicrosoftManifest.name, "microsoft-authentication");
		assert.equal(MicrosoftManifest.publisher, "vscode");
		assert.equal(MicrosoftManifest.main, "./out/extension.js");
		assert.deepEqual(
			MicrosoftManifest.contributes.authentication.map((Each) => Each.id),
			["microsoft", "microsoft-sovereign-cloud"],
		);
		const Properties = MicrosoftManifest.contributes.configuration.flatMap(
			(Each) => Object.entries(Each.properties ?? {}),
		);
		const Implementation = Properties.find(
			([Name]) => Name === "microsoft-authentication.implementation",
		);
		assert.ok(
			Implementation,
			"microsoft-authentication.implementation configuration must be contributed",
		);
		assert.equal(Implementation[1].default, "msal");
		assert.deepEqual(Implementation[1].enum, ["msal", "msal-no-broker"]);
	},
);

Check("product.json grants every Microsoft auth enabled API proposal", () => {
	const Granted = new Set(
		Product.extensionEnabledApiProposals[
			"vscode.microsoft-authentication"
		] ?? [],
	);
	assert.deepEqual([...Granted].sort(), [
		"authIssuers",
		"authSessionExpiration",
		"authenticationChallenges",
		"nativeWindowHandle",
	]);
	for (const Proposal of MicrosoftManifest.enabledApiProposals) {
		assert.ok(
			Granted.has(Proposal),
			`product.json is missing Microsoft auth proposal ${Proposal}`,
		);
	}
});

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

// --- Settings sync: the Land sync store backend and stock channel shapes ---

const SyncRust = Read(
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/UserData/UserDataSync.rs",
);
const SyncOperations = [
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/UserData/UserDataSync/Operations.rs",
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/UserData/UserDataSync/State.rs",
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/UserData/UserDataSync/StoreRoot.rs",
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/UserData/UserDataSync/ManualSync.rs",
]
	.map((Path) => Read(Path))
	.join("\n");
const UpstreamSync = Read(
	"Dependency/Microsoft/Dependency/Editor/src/vs/platform/userDataSync/common/userDataSyncServiceIpc.ts",
);
const UpstreamSyncTypes = Read(
	"Dependency/Microsoft/Dependency/Editor/src/vs/platform/userDataSync/common/userDataSync.ts",
);
const ProductText = Read("Element/Sky/Public/product.json");

Check(
	"settings sync answers the shared-process channel surface and names its store",
	() => {
		assert.match(
			UpstreamSyncTypes,
			/export const enum SyncStatus\s*\{[\s\S]*?Idle = 'idle'/,
		);
		assert.match(UpstreamSyncTypes, /Uninitialized = 'uninitialized'/);
		assert.match(
			SyncRust,
			/"userDataSync:_getInitialData" => Some\(Ok\(Operations::InitialData::Fn\(\)\)\)/,
		);
		assert.match(
			SyncOperations,
			/"idle"/,
			"the store-backed status is the upstream idle state",
		);
		assert.match(
			SyncOperations,
			/"uninitialized"/,
			"the no-store status is the upstream uninitialized state",
		);
		assert.match(
			SyncRust,
			/"userDataSyncAccount:_getInitialData" \| "userDataSyncAccount:getAccount" => \{?\s*Some\(Ok\(State::AccountOf::Fn\(\)\)\)/,
		);
		assert.match(
			SyncRust,
			/"userDataSyncMachines:getMachines" => \{?\s*Some\(Ok\(Operations::Machines::Fn\(\)\)\)/,
		);
		assert.match(
			ProductText,
			/"configurationSync\.store": \{[\s\S]*?"url": "fiddee:\/\/sync-store"/,
			"product.json advertises the Land sync store URL",
		);
	},
);

Check(
	"every upstream userDataSync channel method is answered by the live route",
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
			"userDataSyncAccount:updateAccount",
			"userDataSyncStoreManagement:switch",
			"userDataSyncStoreManagement:getPreviousUserDataSyncStore",
			"userDataAutoSync:triggerSync",
			"userDataAutoSync:turnOn",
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
		assert.ok(
			SyncRust.includes('"userDataSync:manualSync/"'),
			"manualSync/* is routed through ManualSync::Dispatch::Fn",
		);
	},
);

Check(
	"store operations refuse without a usable store and turnOff stays an idempotent no-op",
	() => {
		assert.match(
			SyncOperations,
			/"Settings Sync store is not configured in Land: \{Method\}/,
			"RequireStore names the missing store",
		);
		assert.match(
			SyncRust,
			/"userDataAutoSync:triggerSync" => \{?\s*Some\(Operations::TriggerSync::Fn\(Arguments\)\)/,
		);
		assert.match(
			SyncRust,
			/"userDataAutoSync:turnOff" => \{?\s*Some\(Operations::AutoSyncTurnOff::Fn\(Arguments\)\)/,
		);
		assert.match(
			SyncRust,
			/"userDataAutoSync:turnOn" => Some\(Operations::AutoSyncTurnOn::Fn\(\)\)/,
		);
		assert.match(
			SyncOperations,
			/fn Fn\(\) -> Result<serde_json::Value, String> \{/,
			"TriggerSync stays a no-op null without a store or account",
		);
	},
);

Check("the removed non-upstream commands are not answered", () => {
	for (const Method of ["pull", "turnOn", "turnOff"]) {
		assert.ok(
			!SyncRust.includes(`"userDataSync:${Method}"`),
			`userDataSync:${Method} must stay unknown`,
		);
	}
});

// --- Auth wire native serving and TierAuth default -------------------------

const MountainInvoke = Read(
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/DispatchMatch/Invoke/MountainIPCInvoke.rs",
);
const AuthWire = Read(
	"Element/Mountain/Configuration/Source/Track/Effect/CreateEffectForRequest/Authentication/Wire.rs",
);
const WindTier = Read("Element/Wind/Source/Utility/Tier.ts");
const FeatureCoreRegistry = Read(
	"Element/Maintain/FeatureCore/Source/Registry.rs",
);
const LandEnvironment = Read(".env.Land");

Check("auth:* wires are served natively, never forwarded to Cocoon", () => {
	assert.doesNotMatch(
		MountainInvoke,
		/forward_to_cocoon!\("auth"/,
		"no auth wire may forward to Cocoon",
	);
	assert.doesNotMatch(
		MountainInvoke,
		/command\.starts_with\("auth:"\)\s*&&\s*TierRoutesToNode/,
		"the auth tier gate must not forward to Cocoon",
	);
	assert.doesNotMatch(
		MountainInvoke,
		/TierAuth::Const/,
		"Mountain must not gate auth on a compile-time TierAuth baseline",
	);
	for (const Constant of [
		"Auth::Get_Sessions::Const",
		"Auth::Create_Session::Const",
		"Auth::Remove_Session::Const",
		"Auth::Validate_Token::Const",
	]) {
		assert.ok(
			AuthWire.includes(
				`Store::Foundation::Vocabulary::IPC::${Constant}`,
			),
			`Authentication::Wire must match ${Constant}`,
		);
	}
	for (const Call of [
		".GetSessions(",
		".CreateSession(",
		".RemoveSession(",
		".ValidateToken(",
	]) {
		assert.ok(
			AuthWire.includes(Call),
			`Authentication::Wire must call ${Call}`,
		);
	}
	assert.ok(
		AuthWire.includes("SessionsFor::All"),
		"auth:getSessions without a provider reads every stored session",
	);
});

Check(
	"TierAuth defaults to Mountain in env, Wind tier table and FeatureCore",
	() => {
		assert.match(LandEnvironment, /^TierAuth=Mountain$/m);
		assert.match(WindTier, /Auth: Pick<TierAuthValue>\("Auth", "Mountain"/);
		assert.match(
			FeatureCoreRegistry,
			/CapabilityRow::New\(\s*"Auth",\s*"Host",\s*"Mountain",\s*&\["Mountain", "Node", "WebSocket"\],\s*"Authentication host tier",\s*\)\s*\.Strategy\(Strategy::RustNativeHostBoundary\)/,
		);
	},
);
// --- Workbench secret storage: native keyring provider, no localStorage ---

const ChannelRegistry = Read(
	"Element/Common/Configuration/Source/Workbench/IPC/Channel.rs",
);
const Vocabulary = Read(
	"Substrate/Store/Source/Foundation/Vocabulary/IPC/Secrets/Workbench.rs",
);
const SecretRewrite = Read(
	"Element/Rest/Configuration/Source/Rewrite/Resource/SecretStorage.rs",
);
const SecretCompose = Read(
	"Element/Rest/Configuration/Source/Realize/Compose.rs",
);
const SecretInstaller = Read(
	"Element/Sky/Source/Function/Sky/Bridge/Function/InstallSecretStorageProvider.ts",
);
const SecretInstallHost = Read(
	"Element/Sky/Source/Function/Sky/Bridge/Function/InstallHost.ts",
);
const SecretMountainHandler = Read(
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/Editor/Secrets/Operations/SecretsWorkbench.rs",
);
const AuthenticationContract = Read(
	"Element/Common/Configuration/Source/Contract/Authentication.rs",
);

Check(
	"one secrets:workbench channel is declared and mirrored in the vocabulary",
	() => {
		assert.match(
			ChannelRegistry,
			/SecretsWorkbench\s*=>\s*"secrets:workbench"/,
		);
		assert.match(
			Vocabulary,
			/pub const Const: &str = "secrets:workbench";/,
		);
	},
);

Check(
	"the browser workbench construction option receives the native provider",
	() => {
		assert.match(
			SecretRewrite,
			/secretStorageProvider/,
			"the rewrite must match the workbench construction option",
		);
		assert.match(
			SecretRewrite,
			/Secret_Storage_Provider_Global/,
			"the rewrite must replace the option with the route-installed provider global",
		);
		assert.match(
			SecretCompose,
			/SecretStorage::Fn/,
			"Compose must run the secret-storage rewrite for the browser workbench",
		);
		assert.match(
			SecretInstallHost,
			/InstallSecretStorageProvider\(Host\)/,
			"InstallHost must install the provider before the workbench boots",
		);
		assert.match(
			SecretInstaller,
			/Channel\.SecretsWorkbench/,
			"the provider must call the one secrets:workbench channel",
		);
		assert.match(SecretInstaller, /type: "persisted"/);
		assert.doesNotMatch(
			SecretInstaller,
			/LocalStorageSecretStorageProvider|TransparentCrypto|localStorage/,
			"the native provider must not reference the localStorage/TransparentCrypto path",
		);
		assert.match(
			SecretInstaller,
			/"MountainIPCInvoke"/,
			"the provider must go through the host seam's MountainIPCInvoke",
		);
	},
);

Check(
	"the Mountain handler uses the one keyring owner and logs no secret value",
	() => {
		assert.match(SecretMountainHandler, /Secret::Provider::Trait/);
		assert.match(SecretMountainHandler, /GetSecret\(/);
		assert.match(SecretMountainHandler, /StoreSecret\(/);
		assert.match(SecretMountainHandler, /DeleteSecret\(/);
		assert.match(SecretMountainHandler, /GetSecretKeys\(/);
		assert.match(
			SecretMountainHandler,
			/DescribeOperation\("set", &Key\)/,
			"set logging must use the key-only DescribeOperation helper",
		);
		assert.doesNotMatch(
			SecretMountainHandler,
			/dev_log!\([^;]*SecretValue/s,
			"no dev_log! call may receive the secret value",
		);
		assert.match(
			AuthenticationContract,
			/secrets:workbench/,
			"the Authentication contract must document the keyring-backed provider",
		);
		assert.doesNotMatch(
			AuthenticationContract,
			/a follow-up\s+task owns a native keyring-backed secret storage provider/,
			"the stale browser localStorage follow-up claim must be gone",
		);
	},
);

if (Compiled) {
	Check(
		"the compiled browser workbench boot no longer constructs the localStorage provider",
		() => {
			const Boot = Read(
				`${CompiledRoot}/out/vs/code/browser/workbench/workbench.js`,
			);
			assert.doesNotMatch(
				Boot,
				/new LocalStorageSecretStorageProvider\(secretStorageCrypto\)/,
				"the boot must not construct LocalStorageSecretStorageProvider",
			);
			assert.match(
				Boot,
				/secretStorageProvider:\s*globalThis\.__LAND_SECRET_STORAGE_PROVIDER__/,
				"the boot must pass the route-installed native provider",
			);
			const BrowserService = Read(
				`${CompiledRoot}/out/vs/workbench/services/secrets/browser/secretStorageService.js`,
			);
			assert.match(
				BrowserService,
				/environmentService\.options\?\.secretStorageProvider/,
				"BrowserSecretStorageService must read the construction-option provider",
			);
		},
	);
} else {
	Skip(
		"compiled browser workbench secret provider check",
		"Rest target tree is absent",
	);
}

console.log(
	`accounts-auth-sync.selftest: ${Passed} checks passed${Skipped ? `, ${Skipped} skipped` : ""}`,
);
