// Authored deterministic activation selftest for the compiled upstream
// `github-authentication` extension (`out/extension.js`).
//
// It loads the real compiled extension entry in Node with a mocked `vscode`
// module and mocked sibling modules, runs `activate(context)` and checks that
// the `github` authentication provider is registered with the expected options
// and that the enterprise configuration and fetch-setting listeners are wired.
// No network, keyring, OAuth token or real extension host is involved.
//
// Run: node Element/Rest/Test/Accounts/github-auth-activation.selftest.mjs

import assert from "node:assert/strict";
import fs from "node:fs";
import Module from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";

const Here = path.dirname(fileURLToPath(import.meta.url));
const Root = path.resolve(Here, "../../../..");
const ExtensionDirectory = path.join(
	Root,
	"Element/Rest/Target/Microsoft/VSCode/extensions/github-authentication",
);
const Entry = path.join(ExtensionDirectory, "out/extension.js");

if (!fs.existsSync(Entry)) {
	console.log(
		"github-auth-activation.selftest: SKIP (compiled extension entry is absent; run the Rest build first)",
	);
	process.exit(0);
}

const Calls = {
	uriHandlers: [],
	providers: [],
	configListeners: [],
	trustListeners: [],
	showErrorMessage: [],
	showInformationMessage: [],
	commands: [],
	enterpriseUpdates: [],
	engines: [],
	enterpriseProviders: [],
};

const FakeConfiguration = {
	useElectronFetch: true,
	get(Key, Default) {
		if (Key === "github-authentication.useElectronFetch") {
			return this.useElectronFetch;
		}
		return Default;
	},
};

const FakeVSCode = {
	Uri: { parse: (Value) => Value },
	window: {
		registerUriHandler(Handler) {
			Calls.uriHandlers.push(Handler);
			return { dispose() {} };
		},
		async showErrorMessage(Message, Options) {
			Calls.showErrorMessage.push({ Message, Options });
			return undefined;
		},
		async showInformationMessage(Message, Options, ...Items) {
			Calls.showInformationMessage.push({ Message, Options, Items });
			return undefined;
		},
	},
	authentication: {
		registerAuthenticationProvider(ID, Label, Provider, Options) {
			Calls.providers.push({ ID, Label, Provider, Options });
			return { dispose() {} };
		},
	},
	workspace: {
		isTrusted: true,
		getConfiguration() {
			return FakeConfiguration;
		},
		onDidChangeConfiguration(Listener) {
			Calls.configListeners.push(Listener);
			return { dispose() {} };
		},
		onDidGrantWorkspaceTrust(Listener) {
			Calls.trustListeners.push(Listener);
			return { dispose() {} };
		},
	},
	l10n: {
		t(Message, ...Arguments) {
			return Arguments.length
				? `${Message} ${Arguments.join(" ")}`
				: Message;
		},
	},
	commands: {
		async executeCommand(...Arguments) {
			Calls.commands.push(Arguments);
			return undefined;
		},
	},
};

class FakeUriEventHandler {
	constructor() {
		this.Disposed = false;
	}
	dispose() {
		this.Disposed = true;
	}
}

class FakeGitHubSessionEngine {
	constructor(Context, UriHandler) {
		this.Context = Context;
		this.UriHandler = UriHandler;
		Calls.engines.push(this);
	}
	dispose() {}
}

class FakeGitHubEnterpriseAuthenticationProvider {
	constructor(Context, UriHandler) {
		this.Context = Context;
		this.UriHandler = UriHandler;
		Calls.enterpriseProviders.push(this);
	}
	async update(Uris, Options) {
		Calls.enterpriseUpdates.push({ Uris, Options });
	}
	dispose() {}
}

const Fakes = {
	"./github.js": {
		UriEventHandler: FakeUriEventHandler,
		GitHubSessionEngine: FakeGitHubSessionEngine,
	},
	"./githubEnterprise.js": {
		GitHubEnterpriseAuthenticationProvider:
			FakeGitHubEnterpriseAuthenticationProvider,
	},
	"./common/enterpriseConfiguration.js": {
		enterpriseUrisSetting: "github-enterprise.uris",
		getEnterpriseUris: () => [],
	},
	"./common/enterpriseStorage.js": {
		enterpriseUriSetting: "github-enterprise.uri",
	},
	"./common/notification.js": {
		getSafeNotificationMessage: (Message) => Message,
	},
};

const OriginalLoad = Module._load;
Module._load = function (Request, Parent, IsMain) {
	if (Request === "vscode") return FakeVSCode;
	if (
		Parent &&
		Parent.filename === Entry &&
		Object.prototype.hasOwnProperty.call(Fakes, Request)
	) {
		return Fakes[Request];
	}
	return OriginalLoad.call(this, Request, Parent, IsMain);
};

let Passed = 0;
function Check(Name, Function) {
	Function();
	Passed += 1;
	console.log(`  ok ${Name}`);
}

try {
	const Extension = Module.createRequire(import.meta.url)(Entry);
	assert.equal(typeof Extension.activate, "function");

	const Context = { subscriptions: [] };
	await Extension.activate(Context);

	Check("registers the github authentication provider on activation", () => {
		assert.equal(Calls.providers.length, 1);
		const Registered = Calls.providers[0];
		assert.equal(Registered.ID, "github");
		assert.equal(Registered.Label, "GitHub");
		assert.ok(Registered.Provider instanceof FakeGitHubSessionEngine);
		assert.equal(Registered.Options.supportsMultipleAccounts, true);
		assert.deepEqual(Registered.Options.supportedAuthorizationServers, [
			"https://github.com/login/oauth",
		]);
	});

	Check("wires the engine, URI handler and enterprise provider", () => {
		assert.equal(Calls.engines.length, 1);
		assert.ok(Calls.engines[0].UriHandler instanceof FakeUriEventHandler);
		assert.equal(Calls.uriHandlers.length, 1);
		assert.equal(Calls.uriHandlers[0], Calls.engines[0].UriHandler);
		assert.equal(Calls.enterpriseProviders.length, 1);
		assert.equal(
			Calls.enterpriseProviders[0].UriHandler,
			Calls.engines[0].UriHandler,
		);
		// uri handler, its registration, engine, provider registration,
		// enterprise provider, two configuration listeners and the trust
		// listener.
		assert.equal(Context.subscriptions.length, 8);
	});

	Check("initializes enterprise configuration with the trusted URIs", () => {
		assert.equal(Calls.enterpriseUpdates.length, 1);
		assert.deepEqual(Calls.enterpriseUpdates[0].Uris, []);
		assert.equal(Calls.enterpriseUpdates[0].Options.legacyUri, undefined);
		assert.equal(Calls.showErrorMessage.length, 0);
	});

	Check("subscribes to configuration and workspace-trust changes", () => {
		assert.equal(Calls.configListeners.length, 2);
		assert.equal(Calls.trustListeners.length, 1);
	});

	// The second configuration listener reacts to the fetch setting changing.
	FakeConfiguration.useElectronFetch = false;
	for (const Listener of Calls.configListeners) {
		await Listener({
			affectsConfiguration: (Key) =>
				Key === "github-authentication.useElectronFetch",
		});
	}
	Check("asks for a reload when useElectronFetch changes", () => {
		assert.equal(Calls.showInformationMessage.length, 1);
		const Asked = Calls.showInformationMessage[0];
		assert.match(Asked.Message, /Reload required/);
		assert.equal(Asked.Options.modal, true);
		assert.deepEqual(Asked.Items, ["Reload Window"]);
		assert.equal(Calls.commands.length, 0);
	});

	// Trusting the workspace refreshes the enterprise configuration again.
	await Calls.trustListeners[0]();
	Check("refreshes enterprise configuration when trust is granted", () => {
		assert.equal(Calls.enterpriseUpdates.length, 2);
		assert.equal(Calls.showErrorMessage.length, 0);
	});
} finally {
	Module._load = OriginalLoad;
}

console.log(`github-auth-activation.selftest: ${Passed} checks passed`);
