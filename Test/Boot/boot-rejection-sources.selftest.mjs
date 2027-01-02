// Classification (task-160): cross-package integration selftest: mixes behaviour mirrors (idempotent start wrapper, loopback font rebase) with source-wiring checks across Cocoon/Mountain/Sky/Rest/Store owners. Keep the source-wiring checks until owner behavior tests cover those paths.
// Authored static/behavioural source selftest for the attempt-14 boot residuals:
// duplicate extension-host start, non-string code-action kinds, auto-sync
// trigger refusal and the persisted file-icon-theme origin port.
//
// Reads source files only; builds nothing and touches no network.
//
// Run: node Element/Rest/Test/Boot/boot-rejection-sources.selftest.mjs

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const Here = path.dirname(fileURLToPath(import.meta.url));
const Root = path.resolve(Here, "../../../..");
const Read = (Relative) => fs.readFileSync(path.join(Root, Relative), "utf8");
const Exists = (Relative) => fs.existsSync(path.join(Root, Relative));

let Passed = 0;
function Check(Name, Function) {
	Function();
	Passed += 1;
	console.log(`  ok ${Name}`);
}

// --- 1. Extension host already started! -----------------------------------

const CocoonMain = Read(
	"Element/Cocoon/Source/Bootstrap/Implementation/Cocoon/Main.ts",
);
const CocoonDrive = Read(
	"Element/Cocoon/Source/Protocol/Drive/Function/Drive.ts",
);
const MountainInitData = Read(
	"Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/ExtensionHost/ConstructExtensionHostInitializationData.rs",
);

Check(
	"Cocoon patches _startExtensionHost to reuse the first start promise",
	() => {
		assert.match(
			CocoonMain,
			/async function InstallIdempotentExtensionHostStart\(Out: string\)/,
		);
		assert.match(
			CocoonMain,
			/vs\/workbench\/api\/common\/extHostExtensionService\.js/,
		);
		assert.match(
			CocoonMain,
			/Module\?\.\s*AbstractExtHostExtensionService\?\.\s*prototype|Module\?\.AbstractExtHostExtensionService\?\.prototype/,
		);
		assert.match(
			CocoonMain,
			/typeof Prototype\._startExtensionHost !== "function"/,
		);
		assert.match(CocoonMain, /this\.__landStartPromise === undefined/);
		assert.match(
			CocoonMain,
			/this\.__landStartPromise = Original\.call\(this\)/,
		);
		assert.match(CocoonMain, /return this\.__landStartPromise/);
	},
);

Check(
	"Cocoon installs the idempotent start before importing the ext host process",
	() => {
		const InstallAt = CocoonMain.indexOf(
			"await InstallIdempotentExtensionHostStart(Out)",
		);
		const ImportAt = CocoonMain.indexOf(
			'"vs/workbench/api/node/extensionHostProcess.js"',
		);
		assert.ok(InstallAt > 0, "install call missing");
		assert.ok(ImportAt > 0, "ext host import missing");
		assert.ok(
			InstallAt < ImportAt,
			"the prototype patch must run before the vanilla process module instantiates the service",
		);
	},
);

Check("Drive keeps its start call and Mountain keeps autoStart false", () => {
	assert.match(
		CocoonDrive,
		/await ExtensionService\.\$startExtensionHost\(\{/,
	);
	assert.match(MountainInitData, /"autoStart":\s*false/);
});

Check(
	"the idempotence wrapper resolves a second start with the first promise",
	() => {
		// Mirror the emitted wrapper over a minimal service double.
		let Calls = 0;
		let Release;
		class Service {
			_startExtensionHost() {
				Calls += 1;
				return new Promise((Resolve) => {
					Release = Resolve;
				});
			}
		}
		const Original = Service.prototype._startExtensionHost;
		Service.prototype._startExtensionHost = function () {
			if (this.__landStartPromise === undefined) {
				this.__landStartPromise = Original.call(this);
			}
			return this.__landStartPromise;
		};
		const Instance = new Service();
		const First = Instance._startExtensionHost();
		const Second = Instance._startExtensionHost();
		assert.equal(Calls, 1);
		assert.equal(First, Second);
		Release();
	},
);

// --- 2. other.value.startsWith is not a function ---------------------------

const SkyLanguageMetadata = Read(
	"Element/Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures/Function/Metadata/ApplyRegistrationMetadata.ts",
);

const SkyKindValueOf = Read(
	"Element/Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures/Function/Normalize/KindValueOf.ts",
);

Check("Sky code-action provider metadata maps kinds to strings", () => {
	const CodeActionBlock = SkyLanguageMetadata.slice(
		SkyLanguageMetadata.indexOf("const CodeAction = Metadata.codeAction;"),
		SkyLanguageMetadata.indexOf("const CodeAction = Metadata.codeAction;") +
			900,
	);
	assert.ok(CodeActionBlock.length > 0, "code action metadata block missing");
	assert.match(
		CodeActionBlock,
		/Provider\.providedCodeActionKinds\s*=\s*CodeAction\.providedCodeActionKinds\.map\(\(Kind: any\)\s*=>\s*KindValueOf\(Kind\)/s,
		"providedCodeActionKinds must be string[] (renderer wraps each entry in new HierarchicalKind)",
	);
	assert.doesNotMatch(
		CodeActionBlock,
		/Provider\.providedCodeActionKinds\s*=\s*CodeAction\.providedCodeActionKinds\.map\(\(Kind: any\)\s*=>\s*KindOf\(Kind\)/s,
		"KindOf objects are not valid code-action kinds",
	);
	assert.match(SkyKindValueOf, /export default \(Value: any\): string => \{/);
});

Check("the renderer expects code-action kinds as plain strings", () => {
	const Compiled = "Element/Rest/Target/Microsoft/VSCode/out";
	if (
		!Exists(
			`${Compiled}/vs/workbench/api/browser/mainThreadLanguageFeatures.js`,
		)
	) {
		return;
	}
	assert.match(
		Read(
			`${Compiled}/vs/workbench/api/browser/mainThreadLanguageFeatures.js`,
		),
		/providedCodeActionKinds:\s*metadata\.providedKinds/,
	);
});

// --- 3. UserDataSync triggerSync refusal ----------------------------------

const UserDataSync = Read(
	"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/UserData/UserDataSync.rs",
);

Check(
	"triggerSync is an honest disabled no-op while turnOn still refuses",
	() => {
		assert.match(
			UserDataSync,
			/"userDataAutoSync:triggerSync"\s*=>\s*Some\(Ok\(Value::Null\)\)/,
		);
		assert.doesNotMatch(UserDataSync, /Refuse\("triggerSync"\)/);
		assert.match(
			UserDataSync,
			/"userDataAutoSync:turnOn"\s*=>\s*Refuse\("turnOn"\)/,
		);
		assert.match(
			UserDataSync,
			/fn UserDataAutoSync_Trigger_Is_Noop_When_Disabled\(\)/,
		);
		assert.doesNotMatch(
			UserDataSync.slice(
				UserDataSync.indexOf(
					"fn UserDataSync_Refuses_Provider_Operations()",
				),
				UserDataSync.indexOf(
					"fn UserDataAutoSync_Trigger_Is_Noop_When_Disabled()",
				),
			),
			/"userDataAutoSync:triggerSync"/,
			"triggerSync must not be in the refused-operation loop",
		);
	},
);

// --- 4. Persisted file-icon-theme stylesheet origin ------------------------

const IconRewrite = Read(
	"Element/Rest/Configuration/Source/Rewrite/Resource/Icon.rs",
);
const IconRebase = Read(
	"Element/Rest/Configuration/Source/Rewrite/Program/Icon/Rebase.ts",
);
const IconRebaseRs = Read(
	"Element/Rest/Configuration/Source/Rewrite/Resource/Icon/Rebase.rs",
);
const IconStorageMarker = Read(
	"Element/Rest/Configuration/Source/Rewrite/Resource/Icon/StorageMarker.rs",
);
const Vocabulary = Read(
	"Substrate/Store/Source/Foundation/Vocabulary/Marker/Icon_Theme_Storage.rs",
);

Check(
	"the icon rewrite inserts the storage rebase after fromStorageData parses storage",
	() => {
		assert.match(IconRewrite, /pub mod Rebase;/);
		assert.match(IconRewrite, /pub mod StorageMarker;/);
		assert.match(
			IconRewrite,
			/Normalised\.ends_with\("fileIconThemeData\.js"\)/,
		);
		assert.match(
			IconRewrite,
			/let StorageAnchor = "const data = JSON\.parse\(input\);";/,
		);
		assert.match(IconRewrite, /&Rebase\(\),\s*StorageMarker,/s);
		assert.match(IconRebaseRs, /"Icon\/Rebase"/);
		assert.match(IconStorageMarker, /Marker::Icon_Theme_Storage/);
		assert.match(
			Vocabulary,
			/pub const Const: &str =\s*"\/\* __LAND_FILE_ICON_THEME_STORAGE_REBASE_V1__ \*\/";/s,
		);
		assert.match(IconRebase, /__LAND_FILE_ICON_THEME_STORAGE_REBASE_V1__/);
	},
);

Check(
	"persisted loopback font URLs are rebased onto the current origin",
	() => {
		const Current = "http://localhost:23262";
		assert.equal(
			'@font-face { src: url("http://localhost:18945/Static/extensions/theme-seti/icons/seti.woff") format("woff"); }'.replace(
				/https?:\/\/(?:localhost|127\.0\.0\.1|\[::1\]):\d+/g,
				Current,
			),
			'@font-face { src: url("http://localhost:23262/Static/extensions/theme-seti/icons/seti.woff") format("woff"); }',
		);
		assert.equal(
			"https://cdn.example/font.woff".replace(
				/https?:\/\/(?:localhost|127\.0\.0\.1|\[::1\]):\d+/g,
				Current,
			),
			"https://cdn.example/font.woff",
		);
	},
);

Check(
	"the compiled file-icon-theme module still carries the unique storage anchor",
	() => {
		const Compiled =
			"Element/Rest/Target/Microsoft/VSCode/out/vs/workbench/services/themes/browser/fileIconThemeData.js";
		if (!Exists(Compiled)) {
			return;
		}
		const Text = Read(Compiled);
		assert.equal(
			Text.split("const data = JSON.parse(input);").length - 1,
			1,
			"the literal storage anchor must occur exactly once",
		);
		assert.match(Text, /static fromStorageData\(storageService\)/);
	},
);

console.log(`boot-rejection-sources.selftest: ${Passed} checks passed`);
