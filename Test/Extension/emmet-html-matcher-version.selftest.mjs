// Classification (task-160): build/asset version-pin selftest (upstream package.json, pnpm lockfiles, workspace alias manifest and installed module behavior). No Element source-body readers; keep as a dependency-pin contract.
// Authored deterministic selftest for the Emmet HTML matcher pin:
//   - upstream `extensions/emmet` declares `@emmetio/html-matcher@^0.3.3` and
//     the upstream editor lockfile resolves that range to 0.3.3;
//   - Rest's workspace manifest installs 1.3.0 for Rest itself and an
//     `@emmetio/html-matcher-0.3` npm alias for the upstream-pinned 0.3.3 so
//     the workspace pnpm virtual store has a candidate that satisfies the
//     extension range;
//   - the root lockfile records the alias importer and the 0.3.3 package and
//     snapshot entries;
//   - when 0.3.3 is installed, its default export parses HTML into a tree
//     with children (1.3.0's default export returns `null` for the same
//     input), and the compiled Rest `parseDocument.js` returns a root with
//     children when it resolves the pinned 0.3.3 matcher.
//
// Run: node Element/Rest/Test/Extension/emmet-html-matcher-version.selftest.mjs

import assert from "node:assert/strict";
import fs from "node:fs";
import Module from "node:module";
import path from "node:path";
import { fileURLToPath } from "node:url";

const Here = path.dirname(fileURLToPath(import.meta.url));
const Land = path.resolve(Here, "../../../..");
const Rest = path.join(Land, "Element/Rest");
const Upstream = path.join(Land, "Dependency/Microsoft/Dependency/Editor");
const UpstreamEmmet = path.join(Upstream, "extensions/emmet");
const Need = Module.createRequire(import.meta.url);

let Passed = 0;
function Check(Name, Function) {
	Function();
	Passed += 1;
	console.log(`  ok ${Name}`);
}

const Sample = "<div><span>Hello</span></div>";

Check("upstream emmet declares html-matcher ^0.3.3 and locks 0.3.3", () => {
	assert.equal(
		JSON.parse(
			fs.readFileSync(path.join(UpstreamEmmet, "package.json"), "utf8"),
		).dependencies["@emmetio/html-matcher"],
		"^0.3.3",
	);
	const Lock = fs.readFileSync(path.join(Upstream, "pnpm-lock.yaml"), "utf8");
	assert.match(
		Lock,
		/'@emmetio\/html-matcher':\s*\n\s*specifier: \^0\.3\.3\s*\n\s*version: 0\.3\.3/,
	);
	assert.match(
		Lock,
		/'@emmetio\/html-matcher@0\.3\.3':\s*\n\s*resolution: \{integrity: sha512-\+aeGmFXoR36nk2qzqPhBnWjnB38BV\+dreTh\/tsfbWP9kHv7fqRa9XuG1BSQFbPtKzsjUsBvGXkgGU3G8MkMw6A==\}/,
	);
});

Check(
	"Rest manifest pins html-matcher 1.3.0 and aliases the upstream 0.3.3",
	() => {
		const Manifest = JSON.parse(
			fs.readFileSync(path.join(Rest, "package.json"), "utf8"),
		);
		assert.equal(Manifest.dependencies["@emmetio/html-matcher"], "1.3.0");
		assert.equal(
			Manifest.dependencies["@emmetio/html-matcher-0.3"],
			"npm:@emmetio/html-matcher@0.3.3",
		);
	},
);

Check(
	"root lockfile records the alias importer and 0.3.3 package entries",
	() => {
		const Documents = Need("yaml").parseAllDocuments(
			fs.readFileSync(path.join(Land, "pnpm-lock.yaml"), "utf8"),
		);
		assert.deepEqual(
			Documents.flatMap((Document) =>
				Document.errors.map((Error) => Error.message),
			),
			[],
		);
		const Lock = Documents[Documents.length - 1].toJS();
		assert.deepEqual(
			Lock.importers["Element/Rest"].dependencies[
				"@emmetio/html-matcher-0.3"
			],
			{
				specifier: "npm:@emmetio/html-matcher@0.3.3",
				version: "@emmetio/html-matcher@0.3.3",
			},
		);
		assert.equal(
			Lock.packages["@emmetio/html-matcher@0.3.3"].resolution.integrity,
			"sha512-+aeGmFXoR36nk2qzqPhBnWjnB38BV+dreTh/tsfbWP9kHv7fqRa9XuG1BSQFbPtKzsjUsBvGXkgGU3G8MkMw6A==",
		);
		assert.deepEqual(Lock.snapshots["@emmetio/html-matcher@0.3.3"], {
			dependencies: {
				"@emmetio/stream-reader": "2.2.0",
				"@emmetio/stream-reader-utils": "0.1.0",
			},
		});
		assert.ok(Lock.packages["@emmetio/html-matcher@1.3.0"]);
	},
);

const Matcher033 = (() => {
	const Override = process.env.EMMET_HTML_MATCHER_033;
	if (Override) {
		return Override;
	}
	const Store = path.join(
		Land,
		"node_modules/.pnpm/@emmetio+html-matcher@0.3.3/node_modules/@emmetio/html-matcher",
	);
	return fs.existsSync(path.join(Store, "package.json")) ? Store : undefined;
})();
if (Matcher033) {
	Check("installed 0.3.3 parses HTML into a tree with children", () => {
		const Matcher = Need(Matcher033);
		assert.equal(typeof Matcher.default, "function");
		const Root = Matcher.default(Sample);
		assert.ok(Root, "0.3.3 default export returned null/undefined");
		assert.ok(Array.isArray(Root.children) && Root.children.length > 0);
		assert.equal(Root.children[0].name, "div");
	});

	const Matcher130 = path.join(Rest, "node_modules/@emmetio/html-matcher");
	if (fs.existsSync(path.join(Matcher130, "package.json"))) {
		Check(
			"installed 1.3.0 default export is not the 0.3.3 parser API",
			() => {
				assert.equal(Need(Matcher130).default(Sample), null);
			},
		);
	}

	const Compiled = path.join(
		Rest,
		"Target/Microsoft/VSCode/extensions/emmet/out/parseDocument.js",
	);
	if (fs.existsSync(Compiled)) {
		Check(
			"compiled Rest parseDocument returns an HTML root with pinned 0.3.3",
			() => {
				const OriginalLoad = Module._load;
				Module._load = function (Request, Parent, IsMain) {
					if (Request === "vscode") {
						return {};
					}
					if (Request === "@emmetio/html-matcher") {
						return OriginalLoad.call(
							this,
							Matcher033,
							Parent,
							IsMain,
						);
					}
					return OriginalLoad.apply(this, arguments);
				};
				try {
					delete Need.cache[Compiled];
					const Root = Need(Compiled).getRootNode(
						{
							getText: () => Sample,
							languageId: "html",
							uri: {
								toString: () => "file:///emmet-selftest.html",
							},
							version: 1,
						},
						false,
					);
					assert.ok(
						Root,
						"compiled parseDocument returned null/undefined",
					);
					assert.ok(
						Array.isArray(Root.children) &&
							Root.children.length > 0,
					);
					assert.equal(Root.children[0].name, "div");
				} finally {
					Module._load = OriginalLoad;
					delete Need.cache[Compiled];
				}
			},
		);
	}
} else {
	console.log(
		"  skip installed 0.3.3 behavior checks (set EMMET_HTML_MATCHER_033 or run pnpm install)",
	);
}

console.log(`emmet-html-matcher-version.selftest: ${Passed} checks passed`);
