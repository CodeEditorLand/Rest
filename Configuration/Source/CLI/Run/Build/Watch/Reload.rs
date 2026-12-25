//! # CLI::Run::Build::Watch::Reload: the live dev server (static tree + SSE + state)
//!
//! ## Contract
//!
//! - `State`: the shared dev-session record (`Root`, `Payload`, `Packages`,
//!   `Last`, `Error`, `Reloads`) served at `/_dev/state`.
//! - `Server { Port, Sender, Mounts, State, TLS }`: the bound loopback
//!   endpoint; `TLS` records whether it speaks HTTPS.
//! - `Fn(Port) -> anyhow::Result<Server>`: binds `127.0.0.1:Port` (port `0`
//!   picks a free port; `Server.Port` carries the bound one) with an empty
//!   mount table - the SSE + reload endpoint alone (plain HTTP, tests).
//! - `Fn_Mounted(Port, Mounts, State) -> anyhow::Result<Server>`: the same with
//!   the working-tree mount table (`Mount::Table`) - serves the app and its
//!   assets from disk over plain HTTP.
//! - `Fn_Mounted_TLS(Port, Mounts, State, TLSDir) -> anyhow::Result<Server>`:
//!   the same over HTTPS. A loopback certificate (`localhost`, `127.0.0.1`) is
//!   loaded from `TLSDir/dev-server.pem` + `dev-server-key.pem` (or
//!   `TLSDir/cert.pem` + `key.pem`) when present, else generated with `rcgen`
//!   and written to `TLSDir/dev-server.pem` + `dev-server-key.pem` so it
//!   persists and can be staged/trusted once.
//! - Requests:
//!   - `GET /events`: `text/event-stream`, one `data: reload` line per
//!     `Broadcast` (and one after a lagged receiver);
//!   - `GET /reload`: sends one reload and answers `ok`;
//!   - `GET /_dev/state`: the session record as JSON;
//!   - anything else: resolved through `Mount::Resolve`; `.html` is served with
//!     the reload client injected on the fly (`Inject::Patch_Text`), every file
//!     with `Cache-Control: no-store`, `Access-Control-Allow-Origin: *` and
//!     `Cross-Origin-Resource-Policy: cross-origin`; a miss is a `404` JSON
//!     (never an HTML fallback).
//! - Refuses a bind failure as `Err`; refuses a non-GET/HEAD method with `405`.
//! - `Server::URL(&self) -> String`: `https://127.0.0.1:<Port>` for the TLS server,
//!   `http://127.0.0.1:<Port>` otherwise.
//! - `Server::Broadcast(&self)`: sends one reload to every connected client and
//!   counts it in `State.Reloads`.
//! - `Server::Record(&self, Last, Error)`: updates the session record.
//!
//! ## Limits
//!
//! - No range requests, no compression, no directory listing.
//! - Loopback only, no authentication.
//! - The certificate is self-signed: a webview must accept the loopback trust
//!   (Wry's navigation delegate does for `localhost`/`127.0.0.1`).

pub mod HTTP;

pub mod Listen;

pub mod Session;

pub mod TLS;
