// Classification (task-160): cross-package parity selftest: checks a Rest CSS asset contract, Mountain sandbox/OS accessibility probes, Wind configuration propagation and the Sky DOM gap filler against pinned upstream Editor sources. Keep the owner wiring checks until owner behavior tests cover them.
// Authored static regression selftest for the Land-owned accessibility parity
// fixes for the upstream axe-core smoke suite:
//
//   - Rest-owned workbench CSS asset: getting-started level-label contrast and
//     Dark 2026 prominent status bar contrast (scoped override)
//   - platform/stock accessibility handling: Mountain's OS screen-reader probe
//     (`SandboxAccessibilitySupport`) is published in the sandbox
//     configuration, Wind adopts the boolean `accessibilitySupport` into the
//     configuration the stock workbench `AccessibilityService` reads, and Sky
//     keeps the renderer-local DOM gap filler for pinned upstream 1.152 gaps
//     with its progressbar accessible name derived from stock-localized DOM
//     text (no hardcoded English label)
//
// Upstream VS Code stays stock; this test reads only Land-owned assets/sources
// plus the stock theme JSON needed to prove the contrast arithmetic and the
// stock accessibility service that consumes the platform signal.
//
// Run: node Element/Rest/Test/Accessibility/upstream-accessibility-parity.selftest.mjs

import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, "../../../..");
const themeRoot =
	"Dependency/Microsoft/Dependency/Editor/extensions/theme-defaults/themes";
const readText = (relative) =>
	fs.readFileSync(path.join(root, relative), "utf8");
const exists = (relative) => fs.existsSync(path.join(root, relative));
const readTree = (relative) => {
	const files = [];
	const walk = (directory) => {
		for (const entry of fs.readdirSync(path.join(root, directory), {
			withFileTypes: true,
		})) {
			const child = path.join(directory, entry.name);
			if (entry.isDirectory()) walk(child);
			else if (entry.name.endsWith(".ts")) files.push(child);
		}
	};
	walk(relative);
	return files
		.sort()
		.map((file) => readText(file))
		.join("\n");
};

// Stock VS Code color themes are JSONC (comments/trailing commas). Strip both
// outside string literals before JSON.parse.
function parseJSONC(text) {
	let withoutComments = "";
	let inString = false;
	for (let index = 0; index < text.length; index += 1) {
		const character = text[index];
		const next = text[index + 1];
		if (inString) {
			withoutComments += character;
			if (character === "\\" && index + 1 < text.length) {
				withoutComments += next;
				index += 1;
			} else if (character === '"') {
				inString = false;
			}
			continue;
		}
		if (character === '"') {
			inString = true;
			withoutComments += character;
		} else if (character === "/" && next === "/") {
			while (index < text.length && text[index] !== "\n") index += 1;
			withoutComments += "\n";
		} else if (character === "/" && next === "*") {
			index += 2;
			while (
				index < text.length &&
				!(text[index] === "*" && text[index + 1] === "/")
			)
				index += 1;
			index += 1;
		} else {
			withoutComments += character;
		}
	}

	let withoutTrailingCommas = "";
	inString = false;
	for (let index = 0; index < withoutComments.length; index += 1) {
		const character = withoutComments[index];
		if (inString) {
			withoutTrailingCommas += character;
			if (character === "\\" && index + 1 < withoutComments.length) {
				withoutTrailingCommas += withoutComments[index + 1];
				index += 1;
			} else if (character === '"') {
				inString = false;
			}
			continue;
		}
		if (character === '"') {
			inString = true;
			withoutTrailingCommas += character;
			continue;
		}
		if (character === ",") {
			let lookahead = index + 1;
			while (
				lookahead < withoutComments.length &&
				/\s/.test(withoutComments[lookahead])
			)
				lookahead += 1;
			if (
				withoutComments[lookahead] === "}" ||
				withoutComments[lookahead] === "]"
			)
				continue;
		}
		withoutTrailingCommas += character;
	}
	return JSON.parse(withoutTrailingCommas);
}

let passed = 0;
let skipped = 0;
function check(name, body) {
	body();
	passed += 1;
	console.log(`  ok ${name}`);
}
function skip(name, reason) {
	skipped += 1;
	console.log(`  skip ${name} (${reason})`);
}

// --- WCAG 2.x contrast helpers ------------------------------------------------

function parseHex(value) {
	const hex = value.trim().replace(/^#/, "");
	assert.match(
		hex,
		/^[0-9a-fA-F]{6}$/,
		`expected an opaque six-digit color, got ${value}`,
	);
	return [0, 2, 4].map((offset) =>
		Number.parseInt(hex.slice(offset, offset + 2), 16),
	);
}
function relativeLuminance(color) {
	const [red, green, blue] = parseHex(color).map((channel) => {
		const normalized = channel / 255;
		return normalized <= 0.04045
			? normalized / 12.92
			: Math.pow((normalized + 0.055) / 1.055, 2.4);
	});
	return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}
function contrastRatio(first, second) {
	const firstLuminance = relativeLuminance(first);
	const secondLuminance = relativeLuminance(second);
	return (
		(Math.max(firstLuminance, secondLuminance) + 0.05) /
		(Math.min(firstLuminance, secondLuminance) + 0.05)
	);
}
function mixHex(foreground, background, foregroundWeight) {
	const foregroundChannels = parseHex(foreground);
	const backgroundChannels = parseHex(background);
	return `#${foregroundChannels
		.map((channel, index) =>
			Math.round(
				channel * foregroundWeight +
					backgroundChannels[index] * (1 - foregroundWeight),
			),
		)
		.map((channel) => channel.toString(16).padStart(2, "0"))
		.join("")}`;
}

const darkTheme = parseJSONC(readText(`${themeRoot}/2026-dark.json`));
const lightTheme = parseJSONC(readText(`${themeRoot}/2026-light.json`));
const darkModern = parseJSONC(readText(`${themeRoot}/dark_modern.json`));
const lightModern = parseJSONC(readText(`${themeRoot}/light_modern.json`));

// --- Stock theme values that caused the violations ----------------------------

check(
	"stock Dark 2026 status bar prominent/debugging pairs reproduce the below-4.5:1 baseline",
	() => {
		const colors = darkTheme.colors;
		const prominent = contrastRatio(
			colors["statusBarItem.prominentForeground"],
			colors["statusBarItem.prominentBackground"],
		);
		const hover = contrastRatio(
			colors["statusBarItem.prominentForeground"],
			colors["statusBarItem.prominentHoverBackground"],
		);
		const debugging = contrastRatio(
			colors["statusBar.debuggingForeground"],
			colors["statusBar.debuggingBackground"],
		);
		assert.ok(
			prominent < 4.5,
			`expected stock prominent contrast below 4.5, got ${prominent.toFixed(2)}`,
		);
		assert.ok(
			hover < 4.5,
			`expected stock prominent hover contrast below 4.5, got ${hover.toFixed(2)}`,
		);
		assert.ok(
			debugging < 4.5,
			`expected stock debugging contrast below 4.5, got ${debugging.toFixed(2)}`,
		);
	},
);

check(
	"stock Dark 2026 getting-started level labels reproduce the below-4.5:1 baseline",
	() => {
		const colors = darkTheme.colors;
		const tile =
			colors["welcomePage.tileBackground"] ??
			darkModern.colors["welcomePage.tileBackground"];
		const highlighted = mixHex(colors["button.background"], tile, 0.16);
		const ratio = contrastRatio(
			colors["descriptionForeground"],
			highlighted,
		);
		assert.equal(highlighted.toLowerCase(), "#2b383e");
		assert.ok(
			ratio < 4.5,
			`expected stock level-label contrast below 4.5, got ${ratio.toFixed(2)}`,
		);
	},
);

// --- Land-owned Rest CSS overrides --------------------------------------------

const interactivityCSS = readText(
	"Element/Rest/Configuration/Source/Rewrite/Style/WorkbenchInteractivity.css",
);

const rules = ((css) => {
	return css
		.replace(/\/\*[\s\S]*?\*\//g, "")
		.split("}")
		.map((block) => block.trim())
		.filter((block) => block.includes("{"))
		.map((block) => {
			const open = block.indexOf("{");
			return {
				declarations: block
					.slice(open + 1)
					.replace(/\s+/g, " ")
					.trim(),
				selectors: block
					.slice(0, open)
					.split(",")
					.map((selector) => selector.trim())
					.filter(Boolean),
			};
		});
})(interactivityCSS);
function findRule(selector) {
	const rule = rules.find((each) => each.selectors.includes(selector));
	assert.ok(rule, `missing rule for ${selector}`);
	return rule;
}

check(
	"Rest CSS overrides getting-started level labels with the theme foreground",
	() => {
		assert.ok(
			findRule(
				"html.land-runtime .monaco-workbench .gettingStartedContainer .gettingStartedSlide .getting-started-category .category-levels",
			).declarations.includes(
				"color: var(--vscode-foreground) !important",
			),
		);
		for (const [name, theme, baseTheme] of [
			["Dark 2026", darkTheme, darkModern],
			["Light 2026", lightTheme, lightModern],
		]) {
			const colors = theme.colors;
			const tile =
				colors["welcomePage.tileBackground"] ??
				baseTheme.colors["welcomePage.tileBackground"];
			const foreground = colors.foreground;
			for (const [surfaceName, surface] of [
				["tile", tile],
				[
					"highlighted tile",
					mixHex(colors["button.background"], tile, 0.16),
				],
				[
					"highlighted hover tile",
					mixHex(colors["button.background"], tile, 0.24),
				],
			]) {
				const ratio = contrastRatio(foreground, surface);
				assert.ok(
					ratio >= 4.5,
					`${name} ${surfaceName} contrast ${ratio.toFixed(2)} is below 4.5`,
				);
			}
		}
	},
);

check(
	"Rest CSS overrides Dark 2026 prominent status bar entries to accessible white-on-blue",
	() => {
		const prefix =
			"html.land-runtime .monaco-workbench.vs-dark.vscode-theme-defaults-themes-2026-dark-json .part.statusbar > .items-container > .statusbar-item.prominent-kind";
		const normal = findRule(prefix);
		assert.ok(normal.declarations.includes("color: #ffffff !important"));
		assert.ok(
			normal.declarations.includes(
				"background-color: #297aa0 !important",
			),
		);
		assert.ok(
			findRule(`${prefix} a:active:not(.disabled)`).declarations.includes(
				"background-color: #297aa0 !important",
			),
		);
		const hover = findRule(
			`${prefix}:not(.compact-right):not(.compact-left) a:hover:not(.disabled)`,
		);
		assert.ok(hover.declarations.includes("color: #ffffff !important"));
		assert.ok(
			hover.declarations.includes("background-color: #2b7da3 !important"),
		);
		for (const [label, color] of [
			["prominent", "#297aa0"],
			["prominent active", "#297aa0"],
			["prominent hover", "#2b7da3"],
		]) {
			const ratio = contrastRatio("#ffffff", color);
			assert.ok(
				ratio >= 4.5,
				`${label} contrast ${ratio.toFixed(2)} is below 4.5`,
			);
		}
	},
);

check(
	"Rest CSS contrast override stays runtime-gated and scoped to the Dark 2026 theme class",
	() => {
		assert.ok(
			interactivityCSS.includes(
				"__LAND_WORKBENCH_INTERACTIVITY_CSS_V2__",
			),
		);
		// Every added selector must start with the runtime gate; no global unscoped override.
		for (const rule of rules.filter(
			(each) =>
				each.declarations.includes("#297aa0") ||
				each.declarations.includes("#2b7da3") ||
				each.declarations.includes("var(--vscode-foreground)"),
		)) {
			for (const selector of rule.selectors) {
				assert.ok(
					selector.startsWith("html.land-runtime "),
					`contrast selector must be runtime-gated: ${selector}`,
				);
			}
		}
		assert.ok(
			!interactivityCSS.includes("statusBarItem-prominentBackground"),
		);
	},
);

// --- Platform/stock accessibility handling -----------------------------------

const skyBridge = readTree(
	"Element/Sky/Source/Function/Sky/Bridge/Function/InstallSkyBridge",
);
const windConfiguration = readText(
	"Element/Wind/Source/Function/Install/Function/ResolveConfiguration.ts",
);
const mountainAccessibilitySupport = readText(
	"Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/Sandbox/SandboxAccessibilitySupport.rs",
);
const mountainSandboxConfiguration = readText(
	"Element/Mountain/Configuration/Source/ProcessManagement/InitializationData/Sandbox/ConstructSandboxConfiguration.rs",
);
const stockAccessibilityService = readText(
	"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/services/accessibility/electron-browser/accessibilityService.ts",
);
const stockEnvironmentService = readText(
	"Dependency/Microsoft/Dependency/Editor/src/vs/workbench/services/environment/electron-browser/environmentService.ts",
);

const skyShim = readText(
	"Element/Sky/Source/Function/Sky/Bridge/InstallAccessibility.ts",
);

check("Sky accessibility gap filler installs through InstallSkyBridge", () => {
	assert.ok(skyBridge.includes('case "InstallAccessibility":'));
	assert.ok(
		skyBridge.includes('import("../../../../InstallAccessibility.js")'),
	);
	assert.ok(
		skyBridge.includes(
			"RegisterCleanup: (Cleanup) => Session.Cleanups.push(Cleanup)",
		),
	);
});

check(
	"Sky gap filler patches pinned upstream DOM gaps and derives the progressbar name from stock-localized text",
	() => {
		assert.ok(!skyShim.includes("Walkthrough progress"));
		assert.ok(skyShim.includes("ResolveProgressAccessibleName"));
		assert.ok(skyShim.includes('".category-title"'));
		assert.ok(skyShim.includes('Inner.getAttribute("title")'));
		assert.ok(
			skyShim.includes(
				'if (Outer?.getAttribute("role") === "progressbar")',
			),
		);
		assert.ok(skyShim.includes('Outer.removeAttribute("role")'));
		assert.ok(
			skyShim.includes('Inner.setAttribute("role", "progressbar")'),
		);
		assert.ok(skyShim.includes('Inner.setAttribute("aria-label", Name)'));
		assert.ok(skyShim.includes('Inner.setAttribute("aria-valuemin", "0")'));
		assert.ok(skyShim.includes('Inner.setAttribute("aria-valuenow", "0")'));
		assert.ok(skyShim.includes('Inner.setAttribute("aria-valuemax", "0")'));
		assert.ok(
			skyShim.includes('Inner.setAttribute("aria-valuetext", Title)'),
		);
		assert.ok(
			skyShim.includes(
				'const AllowedListChildTags = new Set(["LI", "SCRIPT", "TEMPLATE"]);',
			),
		);
		assert.ok(skyShim.includes('const Item = Doc.createElement("li");'));
		assert.ok(skyShim.includes("List.insertBefore(Item, Child);"));
		assert.ok(skyShim.includes("Item.appendChild(Child);"));
		assert.ok(
			skyShim.includes(
				"Root.querySelectorAll<HTMLElement>('.tab[role=\"tab\"] [tabindex]')",
			),
		);
		assert.ok(skyShim.includes('Element.removeAttribute("tabindex")'));
		assert.ok(
			skyShim.includes('Tab.classList.contains("close-action-off")'),
		);
		assert.ok(skyShim.includes('Tab.classList.contains("sticky-compact")'));
		assert.ok(skyShim.includes('Action.setAttribute("tabindex", "0")'));
		assert.ok(skyShim.includes("Action.focus()"));
		assert.ok(
			skyShim.includes(
				'Doc.addEventListener("keydown", OnKeyDown, true)',
			),
		);
		assert.ok(
			skyShim.includes(
				'Doc.addEventListener("focusout", OnFocusOut, true)',
			),
		);
		assert.ok(
			skyShim.includes('window.addEventListener("blur", OnWindowBlur)'),
		);
		assert.ok(skyShim.includes("Observer?.observe(Doc.documentElement"));
		assert.ok(skyShim.includes("attributes: true"));
		assert.ok(skyShim.includes("childList: true"));
		assert.ok(skyShim.includes("subtree: true"));
		assert.ok(!skyShim.includes("@codeeditorland/rest"));
		assert.ok(!skyShim.includes("Dependency/Microsoft"));
	},
);

check(
	"Mountain probes the OS screen-reader flag and publishes accessibilitySupport in the sandbox configuration",
	() => {
		assert.ok(
			mountainAccessibilitySupport.includes("LAND_ACCESSIBILITY_SUPPORT"),
		);
		assert.ok(mountainAccessibilitySupport.includes("SPI_GETSCREENREADER"));
		assert.ok(
			mountainAccessibilitySupport.includes("SystemParametersInfoW"),
		);
		assert.ok(
			mountainAccessibilitySupport.includes("CFPreferencesCopyAppValue"),
		);
		assert.ok(mountainAccessibilitySupport.includes("voiceOverOnOffKey"));
		assert.ok(
			mountainAccessibilitySupport.includes("com.apple.universalaccess"),
		);
		assert.ok(
			mountainAccessibilitySupport.includes("ACCESSIBILITY_ENABLED"),
		);
		assert.ok(mountainAccessibilitySupport.includes("GNOME_ACCESSIBILITY"));
		assert.ok(mountainAccessibilitySupport.includes("QT_ACCESSIBILITY"));
		assert.ok(mountainAccessibilitySupport.includes("org.a11y.Status"));
		assert.ok(
			mountainAccessibilitySupport.includes("toolkit-accessibility"),
		);
		assert.ok(mountainAccessibilitySupport.includes("ParseDBusBoolean"));
		assert.ok(
			mountainAccessibilitySupport.includes("ParseGSettingsBoolean"),
		);
		assert.ok(mountainAccessibilitySupport.includes("EnvironmentOverride"));
		assert.ok(
			mountainSandboxConfiguration.includes(
				'"accessibilitySupport": super::SandboxAccessibilitySupport::Fn()',
			),
		);
	},
);

check(
	"Wind adopts the host accessibilitySupport boolean for the stock workbench",
	() => {
		assert.ok(
			windConfiguration.includes(
				'typeof Raw["accessibilitySupport"] === "boolean"',
			),
		);
		assert.ok(
			windConfiguration.includes(
				"accessibilitySupport: HostProcess.accessibilitySupport === true",
			),
		);
		assert.ok(!windConfiguration.includes("accessibilitySupport: false"));
	},
);

check(
	"stock workbench AccessibilityService consumes window.accessibilitySupport",
	() => {
		assert.ok(
			stockAccessibilityService.includes(
				"environmentService.window.accessibilitySupport ? AccessibilitySupport.Enabled : AccessibilitySupport.Disabled",
			),
		);
		assert.ok(
			stockEnvironmentService.includes(
				"accessibilitySupport: this.configuration.accessibilitySupport",
			),
		);
	},
);

// --- Optional compiled-target checks after a rebuild --------------------------

const compiledInteractivity =
	"Element/Rest/Target/Microsoft/VSCode/out/vs/workbench/browser/media/land-workbench-interactivity.css";
if (!exists(compiledInteractivity)) {
	skip(
		"compiled Rest interactivity CSS carries accessibility overrides",
		"Rest compiled tree is absent",
	);
} else if (
	!readText(compiledInteractivity).includes(
		"vscode-theme-defaults-themes-2026-dark-json",
	)
) {
	skip(
		"compiled Rest interactivity CSS carries accessibility overrides",
		"Rest compiled tree still carries the pre-fix asset; rebuild Rest",
	);
} else {
	check(
		"compiled Rest interactivity CSS carries accessibility overrides",
		() => {
			const compiled = readText(compiledInteractivity);
			assert.ok(
				compiled.includes("color: var(--vscode-foreground) !important"),
			);
			assert.ok(
				compiled.includes(
					"vscode-theme-defaults-themes-2026-dark-json",
				),
			);
			assert.ok(
				compiled.includes("background-color: #297aa0 !important"),
			);
			assert.ok(
				compiled.includes("background-color: #2b7da3 !important"),
			);
		},
	);
}

console.log(`[accessibility-parity] ${passed} passed, ${skipped} skipped`);
