//! # CLI::Run::Build::Watch::Reload::Session: the shared state and the bound server
//!
//! ## Contract
//!
//! - `State`: the shared dev-session record served at `/_dev/state`; `Json`
//!   renders it.
//! - `Server`: the bound loopback endpoint (`Port`, `Sender`, `Mounts`,
//!   `State`, `Tls`) with `Url`, `Broadcast`, `Record` and `Mounts`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Server;

pub mod State;
