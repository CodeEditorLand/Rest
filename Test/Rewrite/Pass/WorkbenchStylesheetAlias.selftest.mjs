#!/usr/bin/env node
// Classification (task-160): compiled-module/TypeScript resolver behavior selftest (no source-body readers); executes the authored resolver directly with Node type stripping.
// Element/Rest/Test/Rewrite/Pass/WorkbenchStylesheetAlias.selftest.mjs
//
// Authored selftest for Rewrite::Static::Alias (the resolver Rest appends to
// the compiled web client server). It needs no cargo build and executes the
// authored TypeScript directly with Node's type stripping.
//
//   node Element/Rest/Test/Rewrite/Pass/WorkbenchStylesheetAlias.selftest.mjs
import assert from "node:assert/strict";
import path from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const Here = path.dirname(fileURLToPath(import.meta.url));
const Rest = path.resolve(Here, "../../..");
const { ResolveStaticPath } = await import(
	pathToFileURL(
		path.join(Rest, "Configuration/Source/Rewrite/Static/Alias.ts"),
	).href
);

// The generated workbench stylesheet bundle lives beside `out`, not in it, so
// the browser unit-test renderer's CSS preload never loads a duplicate bundle.
assert.equal(
	ResolveStaticPath("/static/out/vs/code/browser/workbench/workbench.css"),
	"/workbench.css",
	"upstream /static/out workbench stylesheet resolves to the sibling bundle",
);

assert.equal(
	ResolveStaticPath(
		"/Static/Application/vs/code/browser/workbench/workbench.css",
	),
	"/workbench.css",
	"the origin-root /Static/Application alias resolves to the sibling bundle",
);

// Every other product stylesheet keeps its module path under out.
assert.equal(
	ResolveStaticPath("/Static/Application/vs/editor/editor.css"),
	"/out/vs/editor/editor.css",
	"other /Static/Application/vs stylesheets stay in out",
);

assert.equal(
	ResolveStaticPath("/static/out/vs/editor/editor.css"),
	undefined,
	"other upstream /static/out paths stay with the upstream handler",
);

assert.equal(
	ResolveStaticPath("/Static/extensions/git/media/style.css"),
	"/extensions/git/media/style.css",
	"extension assets stay on their tree-relative path",
);

assert.equal(
	ResolveStaticPath("/Static/Application/resources/server/favicon.ico"),
	"/resources/server/favicon.ico",
	"resource assets stay on their tree-relative path",
);

console.log("ok   WorkbenchStylesheetAlias");
