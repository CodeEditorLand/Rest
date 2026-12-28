#!/bin/sh
# Land Node server launcher for upstream test/automation/src/playwrightBrowser.ts.
# Resolves the bundled node binary beside serve.js, falling back to node on PATH.
LAND_SERVER_ROOT="$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)"
if [ -x "$LAND_SERVER_ROOT/node" ]; then
	exec "$LAND_SERVER_ROOT/node" "$LAND_SERVER_ROOT/serve.js" "$@"
fi
exec node "$LAND_SERVER_ROOT/serve.js" "$@"
