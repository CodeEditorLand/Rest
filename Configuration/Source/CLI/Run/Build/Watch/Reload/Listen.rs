//! # CLI::Run::Build::Watch::Reload::Listen: bind the loopback endpoint
//!
//! ## Contract
//!
//! - `Fn(Port) -> anyhow::Result<Server>`: binds with an empty mount table (SSE
//!   + reload only, plain HTTP).
//! - `Fn_Mounted(Port, Mounts, State) -> anyhow::Result<Server>`: binds and
//!   serves the working-tree mount table over plain HTTP.
//! - `Fn_Mounted_TLS(Port, Mounts, State, TLSDir) -> anyhow::Result<Server>`:
//!   the same over HTTPS with the loopback certificate in `TLSDir`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Fn;

pub mod Fn_Mounted;

pub mod Fn_Mounted_TLS;
