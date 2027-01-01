//! # CLI::Run::Build::Watch::Live: the workspace live loop
//!
//! ## Contract
//!
//! - `Struct { Port: u16 }`: the dev-server port.
//! - `Fn(&Struct) -> anyhow::Result<()>`: discovers the Land root and its turbo
//!   packages (`Root`), creates the live payload directory
//!   (`Element/Rest/Target/Dev/Rewrite`, exported as `RestPayloadDir`), starts
//!   the HTTPS dev server (`Reload::Fn_Mounted_TLS` over `Mount::Table`: the
//!   app and its assets served from the working tree, `/_dev/state`, `/events`,
//!   `/reload`), reuses the Sky loopback certificate
//!   (`Element/Sky/dev-server.pem` + `dev-server-key.pem`, generated there when
//!   absent) and copies the certificate to `Target/dev/cert.pem` beside
//!   `Target/dev/URL` for staging, injects the reload client into the Sky pages
//!   and the workbench HTML (`Inject`), watches the pinned Editor `src`, the
//!   Rest compiler sources (`Configuration/Source`, including the rewrite
//!   programs), every package's `Source` tree and root manifests (not the
//!   generated `Configuration` output, so a build cannot retrigger itself), and
//!   the Mountain Rust tree, then coalesces writes (150 ms) and runs one
//!   `Pipeline::Apply` per distinct owner, recording the outcome in the server
//!   state and broadcasting a reload after a clean batch.
//! - `MUST` keep listening after a failed action: the error is printed,
//!   recorded in `/_dev/state` and the loop continues (mechanism: `match` on
//!   the action result).
//! - `MUST` set `RestPayloadDir` before any watcher thread can run a transform
//!   (mechanism: `set_var` before the watcher is created).
//! - Refuses a missing Land root or an unbindable port as `Err` (mechanism:
//!   `?`).
//!
//! ## Limits
//!
//! - One action per owner per batch; a write during an action is picked up by
//!   the next batch.
//! - A change to Rest's own Rust/TypeScript compiler source triggers `cargo
//!   build -p Rest`, but the running watcher keeps the old binary; the new
//!   compiler code takes effect after the watcher is restarted. On Windows the
//!   link fails while the running binary holds its file, which is printed as an
//!   error and the loop continues.
//! - The `Package` action relies on turbo's input hashing and does not pass
//!   `--force`.

pub mod Fn;

/// The live loop's arguments.
pub struct WatchLive {
	/// The dev-server port.
	pub Port: u16,

	/// Sky shell variant the turbo `prepublishOnly` env carries.
	pub Variant: Option<String>,
}
