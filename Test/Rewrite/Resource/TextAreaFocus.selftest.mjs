#!/usr/bin/env node
// Element/Rest/Test/Rewrite/Resource/TextAreaFocus.selftest.mjs
//
// Authored selftest for Rewrite::Resource::TextAreaFocus (the build-time
// rewrite that makes TextAreaInput.isFocused reconcile _hasFocus with the
// textarea's actual DOM focus). It needs no cargo build:
//
//   1. checks the Rust rewrite source still carries the exact emitted anchor
//      and the replacement lines;
//   2. when the compiled upstream module exists in Target, applies the same
//      literal replacement once, asserts the marker and the new method, and
//      asserts a second pass is a no-op;
//   3. runs the rewritten method against a fake TextAreaInput to prove both
//      stale directions heal (stale true on a detached textarea clears,
//      stale false on a focused textarea restores).
//
// Usage: node Element/Rest/Test/Rewrite/Resource/TextAreaFocus.selftest.mjs

import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const Here = path.dirname(fileURLToPath(import.meta.url));
const Rest = path.resolve(Here, "../../..");
const RewriteSource = path.join(
	Rest,
	"Configuration/Source/Rewrite/Resource/TextAreaFocus.rs",
);
const CompiledModule = path.join(
	Rest,
	"Target/Microsoft/VSCode/out/vs/editor/browser/controller/editContext/textArea/textAreaEditContextInput.js",
);

const Marker = "/* __LAND_TEXTAREA_FOCUS_REFRESH__ */";
const Find = "\tisFocused() {\n\t\treturn this._hasFocus;\n\t}\n";
const With =
	"\tisFocused() {\n" +
	"\t\tconst focused = this._textArea.hasFocus();\n" +
	"\t\tif (this._hasFocus !== focused) {\n" +
	"\t\t\tthis._setHasFocus(focused);\n" +
	"\t\t}\n" +
	"\t\treturn this._hasFocus;\n" +
	"\t}\n";

let Failures = 0;
function Check(Name, Condition, Detail) {
	if (Condition) {
		console.log(`ok   ${Name}`);
	} else {
		Failures++;
		console.log(`FAIL ${Name}${Detail ? ": " + Detail : ""}`);
	}
}

const Rust = fs.readFileSync(RewriteSource, "utf8");
for (const Line of [
	'"\\tisFocused() {\\n"',
	'"\\t\\treturn this._hasFocus;\\n"',
	'"\\t\\tconst focused = this._textArea.hasFocus();\\n"',
	'"\\t\\tif (this._hasFocus !== focused) {\\n"',
	'"\\t\\t\\tthis._setHasFocus(focused);\\n"',
	'"\\t\\treturn this._hasFocus;\\n"',
	'pub const Marker:&str = "/* __LAND_TEXTAREA_FOCUS_REFRESH__ */";',
	"Some(Marker)",
]) {
	Check(`Rust source carries ${Line}`, Rust.includes(Line));
}

let RewrittenMethod = With;
if (fs.existsSync(CompiledModule)) {
	const Original = fs.readFileSync(CompiledModule, "utf8");
	const Occurrences = Original.split(Find).length - 1;
	Check(
		"compiled textarea input has exactly one isFocused anchor",
		Occurrences === 1,
		`occurrences=${Occurrences}`,
	);
	if (Occurrences === 1) {
		const Next = Marker + "\n" + Original.replace(Find, With);
		Check("rewrite stamps the marker", Next.startsWith(Marker + "\n"));
		Check("rewrite installs the reconciling method", Next.includes(With));
		Check("rewrite removes the bare old body", !Next.includes(Find));
		const Second = Next.includes(Marker)
			? Next
			: Marker + "\n" + Next.replace(Find, With);
		Check(
			"second pass is a no-op once the marker is present",
			Second === Next,
		);
		const Start = Next.indexOf("\tisFocused() {\n\t\tconst focused");
		const End =
			Next.indexOf(
				"\t}\n",
				Next.indexOf("\t\treturn this._hasFocus;\n", Start),
			) + 3;
		RewrittenMethod = Next.slice(Start, End);
	}
} else {
	console.log(
		`skip compiled-module anchor check (absent: ${CompiledModule})`,
	);
}

const Fake = new Function(
	"return class FakeTextAreaInput {\n" +
		"\tconstructor(DomFocus) {\n" +
		"\t\tthis._hasFocus = true;\n" +
		"\t\tthis._blurEvents = 0;\n" +
		"\t\tthis._focusEvents = 0;\n" +
		"\t\tthis._DomFocus = DomFocus;\n" +
		"\t\tthis._textArea = { hasFocus: () => this._DomFocus };\n" +
		"\t}\n" +
		"\t_setHasFocus(Next) {\n" +
		"\t\tif (this._hasFocus === Next) return;\n" +
		"\t\tthis._hasFocus = Next;\n" +
		"\t\tif (Next) this._focusEvents++; else this._blurEvents++;\n" +
		"\t}\n" +
		RewrittenMethod +
		"};\n",
)();

const StaleTrue = new Fake(false);
Check(
	"stale true on a detached textarea reports false",
	StaleTrue.isFocused() === false,
);
Check(
	"stale true fires exactly one blur transition",
	StaleTrue._blurEvents === 1 && StaleTrue._hasFocus === false,
);
Check(
	"healed editor stays false without another transition",
	StaleTrue.isFocused() === false && StaleTrue._blurEvents === 1,
);

const Focused = new Fake(true);
Check(
	"really focused textarea reports true without a transition",
	Focused.isFocused() === true &&
		Focused._focusEvents === 0 &&
		Focused._blurEvents === 0,
);
Focused._DomFocus = false;
Check(
	"DOM focus loss is observed on the next query",
	Focused.isFocused() === false && Focused._blurEvents === 1,
);

const StaleFalse = new Fake(true);
StaleFalse._hasFocus = false;
Check(
	"stale false on a focused textarea restores true",
	StaleFalse.isFocused() === true && StaleFalse._focusEvents === 1,
);

if (Failures > 0) {
	console.error(`\n${Failures} check(s) failed`);
	process.exit(1);
}
console.log("\nTextAreaFocus selftest passed");
