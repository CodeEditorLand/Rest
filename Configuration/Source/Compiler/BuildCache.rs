//! # Compiler::BuildCache: the build script's compile cache, visible to the library test target
//!
//! ## Contract
//!
//! - `Cache`: includes `Configuration/Build/Cache.rs`, the pure-std
//!   content-addressed cache the build script (`Configuration/Build.rs`) uses
//!   from `Build/Compile.rs` under `LAND_REACTOR_BUILD=1`.
//! - The library declares it only so the cache's unit tests compile and run
//!   with the crate's library test target; the runtime compiler never calls
//!   it.
//!
//! ## Limits
//!
//! - `Configuration/Build.rs` includes the same file directly as
//!   `Compile::Cache`; this module adds no behaviour of its own.

#[path = "../../Build/Cache.rs"]
pub mod Cache;
