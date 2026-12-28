/**
 * # Rest/Configuration/Source/Artifact/Server/Serve.ts: Node server entry placed as `serve.js`.
 *
 * Compiled by `Configuration/Build.rs` `Scripts()` to
 * `OUT_DIR/Artifact/Server/Serve.js` and embedded by
 * `Artifact::Server::Candidate::Fn` as the inline `data:text/javascript,`
 * candidate body. `server-main.js` needs `globalThis._VSCODE_FILE_ROOT`
 * before anything loads: `vs/base/common/network.js` throws
 * `Cannot determine URI for module id!` without it, and `webClientServer.js`
 * computes `APP_ROOT` from that call at module scope.
 */

globalThis._VSCODE_FILE_ROOT = import.meta.dirname + "/out";

await import("./out/server-main.js");

export {};
