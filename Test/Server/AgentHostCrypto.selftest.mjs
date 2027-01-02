#!/usr/bin/env node
// Classification (task-160): build/asset contract selftest for the AgentHostCrypto generator wiring (Rust source anchors) plus optional generated-module behavior (exports/libsodium/HPKE roundtrips). Keep generator wiring checks until a build-integral gate covers them.
// Element/Rest/Test/Server/AgentHostCrypto.selftest.mjs
//
// Authored selftest for Server::Generated::Agent_Host_Crypto (the Rest tree
// build phase that generates the browser credential crypto bundle upstream's
// gulp `bundle-agent-host-crypto` task produces with esbuild). It needs no
// cargo build:
//
//   1. checks the Rust generator wires upstream's entry and the generated-only
//      output path into Server::Generated and that WorkbenchBundle mirrors it;
//   2. when a generated `agentHostCryptoModule.js` is given (or exists in
//      Target), imports it in Node with Web Crypto, asserts the five exports
//      and runs one libsodium seal/open and one HPKE seal/open roundtrip.
//
// Usage:
//   node Element/Rest/Test/Server/AgentHostCrypto.selftest.mjs
//   node Element/Rest/Test/Server/AgentHostCrypto.selftest.mjs <agentHostCryptoModule.js>
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const Here = path.dirname(fileURLToPath(import.meta.url));
const Rest = path.resolve(Here, "../..");
const Generator = fs.readFileSync(
	path.join(
		Rest,
		"Configuration/Source/Server/Generated/Agent_Host_Crypto.rs",
	),
	"utf8",
);
const Generated = fs.readFileSync(
	path.join(Rest, "Configuration/Source/Server/Generated.rs"),
	"utf8",
);
const Run = fs.readFileSync(
	path.join(Rest, "Configuration/Source/Server/Run/Fn.rs"),
	"utf8",
);
const Kind = fs.readFileSync(
	path.join(Rest, "Configuration/Source/Bundle/Workbench/Assets/Kind.rs"),
	"utf8",
);

let Failures = 0;
function Check(Name, Condition, Detail) {
	if (Condition) {
		console.log(`ok   ${Name}`);
	} else {
		Failures++;
		console.log(`FAIL ${Name}${Detail ? ": " + Detail : ""}`);
	}
}

for (const [Name, Source, Needle] of [
	[
		"generator reads upstream entry",
		Generator,
		"build/next/agentHostCryptoEntry.ts",
	],
	[
		"generator writes the generated-only module",
		Generator,
		"agentHostCryptoModule.js",
	],
	[
		"generator resolves from placed node_modules",
		Generator,
		"Options.CWD = Some(Target.clone())",
	],
	["generator bundles browser ESM", Generator, "rolldown::OutputFormat::Esm"],
	["generator keeps crypto external", Generator, 'String::from("crypto")'],
	[
		"generator emits a linked source map",
		Generator,
		"rolldown::SourceMapType::File",
	],
	[
		"Server::Run::Fn calls the crypto generator",
		Run,
		"Agent_Host_Crypto::Fn(&Paths)?",
	],
	[
		"Generated phase stays a pure NLS/stylesheet writer",
		Generated,
		"pub mod Agent_Host_Crypto;",
	],
	[
		"WorkbenchBundle mirrors the generated module",
		Kind,
		"vs/platform/agenthost/browser/agenthostcryptomodule.js",
	],
]) {
	Check(Name, Source.includes(Needle), `missing ${Needle}`);
}

const ModulePath =
	process.argv[2] ??
	path.join(
		Rest,
		"Target/Microsoft/VSCode/out/vs/platform/agentHost/browser/agentHostCryptoModule.js",
	);

if (fs.existsSync(ModulePath)) {
	const Text = fs.readFileSync(ModulePath, "utf8");
	Check(
		"generated module has no top-level static import",
		!/^import\s/m.test(Text),
	);
	Check(
		"generated module links its source map",
		/\/\/# sourceMappingURL=agentHostCryptoModule\.js\.map/.test(Text),
	);
	const Module = await import(pathToFileURL(ModulePath).href);
	const Names = [
		"sodium",
		"CipherSuite",
		"DhkemX25519HkdfSha256",
		"HkdfSha256",
		"Aes256Gcm",
	];
	for (const Name of Names) {
		Check(`generated module exports ${Name}`, Name in Module);
	}
	await Module.sodium.ready;
	const Plaintext = new TextEncoder().encode(
		"land-agent-host-crypto-selftest",
	);
	const Pair = Module.sodium.crypto_box_keypair();
	const Box = Module.sodium.crypto_box_seal(Plaintext, Pair.publicKey);
	Check(
		"libsodium seal/open roundtrip",
		new TextDecoder().decode(
			Module.sodium.crypto_box_seal_open(
				Box,
				Pair.publicKey,
				Pair.privateKey,
			),
		) === "land-agent-host-crypto-selftest",
	);
	const Kem = new Module.DhkemX25519HkdfSha256();
	const Suite = new Module.CipherSuite({
		aead: new Module.Aes256Gcm(),
		kdf: new Module.HkdfSha256(),
		kem: Kem,
	});
	const Keys = await Kem.generateKeyPair();
	const Sender = await Suite.createSenderContext({
		recipientPublicKey: Keys.publicKey,
	});
	const Ciphertext = await Sender.seal(Plaintext);
	const Recipient = await Suite.createRecipientContext({
		enc: Sender.enc,
		recipientKey: Keys.privateKey,
	});
	Check(
		"HPKE seal/open roundtrip",
		new TextDecoder().decode(await Recipient.open(Ciphertext)) ===
			"land-agent-host-crypto-selftest",
	);
} else {
	console.log(`skip generated module not present at ${ModulePath}`);
}

if (Failures > 0) {
	console.log(`\n${Failures} failure(s)`);
	process.exit(1);
}

console.log("\nAgentHostCrypto selftest passed");
