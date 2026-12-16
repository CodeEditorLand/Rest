#!/usr/bin/env bash

# Compile this package's TypeScript into Target/ with Rest.
#
# Like the other Elements' prepublishOnly scripts, this one knows only about
# TypeScript and the compiler that produces it: no cargo, no Rust. Building the
# binary is a separate step, and a script that silently ran `cargo build` would
# be a Rust script wearing a TypeScript name.
#
# The binary is taken from REST_BINARY_PATH when set, then from `Rest` on PATH,
# then from the workspace target directory - a developer, a published package
# and CI respectively have one of those.

set -eu

Rest="${REST_BINARY_PATH:-}"

if [ -z "$Rest" ]; then
	if command -v Rest >/dev/null 2>&1; then
		Rest="Rest"
	elif [ -x ../../Target/debug/Rest ]; then
		Rest="../../Target/debug/Rest"
	elif [ -x ../../Target/release/Rest ]; then
		Rest="../../Target/release/Rest"
	fi
fi

if [ -z "$Rest" ]; then
	printf '[Rest] No compiler found.\n' >&2
	printf '[Rest] Set REST_BINARY_PATH, put Rest on PATH, or build it first.\n' >&2
	exit 1
fi

printf '[Rest] Compiling Source/NPM with %s\n' "$Rest"

"$Rest" compile \
	--input Source/NPM \
	--output Target/NPM \
	--Parallel

"$Rest" compile \
	--input Source/Bin \
	--output Target/Bin \
	--Parallel

# A compiler emits content, not permissions. The CLI wrapper is a program, so the
# executable bit is set here rather than assumed from the output.
chmod +x Target/Bin/Rest.js
