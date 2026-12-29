//! # Test::WatchLive: the pieces the live `Watch` loop is built from
//!
//! ## Contract
//!
//! - `inject_patches_html_once_and_replaces_the_port`: `Inject::Fn_File`
//!   inserts one marked reload script before `</body>`, a second call with the
//!   same port leaves the bytes unchanged, and a call with another port
//!   replaces the block in place.
//! - `reload_broadcasts_one_event_to_an_sse_client`: `Reload::Fn(0)` binds a
//!   free port; a `GET /events` client receives the SSE headers and one `data:
//!   reload` line after `Broadcast()`.
//! - `mounted_tls_serves_https_and_persists_certificate`: `Reload::Fn_Mounted_TLS`
//!   writes `dev-server.pem`/`dev-server-key.pem` into its TLS directory,
//!   reports an `https://` URL, and answers a TLS client that trusts the
//!   written certificate.
//! - `live_payload_dir_overrides_the_embedded_program`: with `RestPayloadDir`
//!   holding `Program/Payload/WebViewPolyfills.js`, `Payload::Entries()`
//!   carries that text; after the variable is cleared the embedded program
//!   returns.
//! - `classify_maps_each_owner`: `Classify` maps a pinned Editor `.ts` to
//!   `VSCode`, a Rewrite `.ts` to `Rewrite`, a Rest compiler source to `Rest`,
//!   a Mountain `.rs` to `Rust` and a package `Source` file to `Package`, while
//!   Mountain files under `Target`, `node_modules`, `Documentation` or
//!   `Configuration/Generated` (its `Surface` and `Rest` trees included) are
//!   ignored regardless of the host's path separator.
//! - `watch_parses_live_and_single_root_forms`: `Watch --Live --Port 0` and a
//!   bare `Watch` parse with no `Input`/`Output`; `--Input`/`--Output` still
//!   parse the single-root form.
//!
//! ## Limits
//!
//! - The reload probe uses one SSE client and one broadcast; it does not
//!   exercise reconnection.
//! - The classify probe uses a scratch Land layout, not the real workspace.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "WatchLive/InjectPatchesHTMLOnceAndReplacesThePort.rs"]
pub mod InjectPatchesHTMLOnceAndReplacesThePort;
#[path = "WatchLive/MountedTLSServesHTTPSAndPersistsCertificate.rs"]
pub mod MountedTLSServesHTTPSAndPersistsCertificate;
#[path = "WatchLive/ReloadBroadcastsOneEventToAnSseClient.rs"]
pub mod ReloadBroadcastsOneEventToAnSseClient;
#[path = "WatchLive/LivePayloadDirOverridesTheEmbeddedProgram.rs"]
pub mod LivePayloadDirOverridesTheEmbeddedProgram;
#[path = "WatchLive/ClassifyMapsEachOwner.rs"]
pub mod ClassifyMapsEachOwner;
#[path = "WatchLive/WatchParsesLiveAndSingleRootForms.rs"]
pub mod WatchParsesLiveAndSingleRootForms;
#[path = "WatchLive/MountResolvesURLsFromHostEntry.rs"]
pub mod MountResolvesURLsFromHostEntry;
#[path = "WatchLive/DevServerServesAppAssetsStateAnd404.rs"]
pub mod DevServerServesAppAssetsStateAnd404;
