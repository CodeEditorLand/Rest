//! # Rest::CLI::Parser::Registry::Render_Prepublish_Script: one public CLI registry leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Render_Prepublish_Script` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

/// Renders `Element/Rest/Configuration/Source/prepublishOnly.sh` from the
/// registry rows.
pub fn Fn() -> Result<String, String> {
	let NPM = Compile_Script_Command("Configuration/Source/NPM", "Target/NPM")?;

	let Bin = Compile_Script_Command("Configuration/Source/Bin", "Target/Bin")?;

	let mut Script = String::new();

	Script.push_str(r#"#!/usr/bin/env bash

# Compile this package's TypeScript into Target/ with Rest.
# Generated from Rest CLI::Parser::Registry::Render_Prepublish_Script; edit the registry, not this script.
#
# Like the other Elements' prepublishOnly scripts, this one knows only about
# TypeScript and the compiler that produces it: no cargo, no Rust. Building the
# binary is a separate step, and a script that silently ran 'cargo build' would
# be a Rust script wearing a TypeScript name.
#
# The binary is taken from REST_BINARY_PATH when set, then from 'Rest' on PATH,
# then from the workspace target directory - a developer, a published package
# and CI respectively have one of those.
#
# This script requires @codeeditorland/common to be built (Target/Generated must
# exist) because the compiled TypeScript imports from it. If Common is not yet
# built (e.g., during initial 'pnpm install'), compilation is skipped with a
# warning. Run the build manually after Common is available.

set -eu

Rest="${REST_BINARY_PATH:-}"

if [ -z "$Rest" ]; then
	# Prefer the workspace target binary before PATH: inside a pnpm script
	# 'Rest' on PATH is the node_modules/.bin shim pointing at
	# Target/Bin/Rest.js, which is exactly what this script is about to
	# produce - picking it up first fails with MODULE_NOT_FOUND on a fresh
	# checkout (or after 'cargo clean').
	if [ -x ../../Target/debug/Rest ]; then
		Rest="../../Target/debug/Rest"
	elif [ -x ../../Target/release/Rest ]; then
		Rest="../../Target/release/Rest"
	elif command -v Rest >/dev/null 2>&1; then
		Rest="Rest"
	fi
fi

if [ -z "$Rest" ]; then
	printf '[Rest] No compiler found.\n' >&2
	printf '[Rest] Set REST_BINARY_PATH, put Rest on PATH, or build it first.\n' >&2
	exit 1
fi

# Check if @codeeditorland/common has been built (Target/Generated exists).
# The compiled Rest.ts imports from @codeeditorland/common/Generated/EnvironmentRegistry/Rest.js
CommonGenerated="../../../Common/Target/Generated/EnvironmentRegistry/Rest.js"
if [ ! -f "$CommonGenerated" ]; then
	printf "[Rest] Skipping compilation: @codeeditorland/common not built yet (missing %s).\n" "$CommonGenerated" >&2
	printf "[Rest] Build Common first (cd ../Common && sh Source/prepublishOnly.sh) or run cargo build -p Rest.\n" >&2
	exit 0
fi

printf "[Rest] Compiling Source/NPM with %s\n" "$Rest"

"#);
	Script.push_str(&NPM);

	Script.push_str("\n\n");

	Script.push_str(&Bin);

	Script.push_str(r#"

# A compiler emits content, not permissions. The CLI wrapper is a program, so the
# executable bit is set here rather than assumed from the output.
chmod +x Target/Bin/Rest.js
"#);
	Ok(Script)
}


use super::Compile_Script_Command::Fn as Compile_Script_Command;

use std::fmt::Write as _;
