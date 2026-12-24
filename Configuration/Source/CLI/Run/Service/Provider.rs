//! # CLI::Run::Service::Provider: print the provider-owned defines for shell entry points
//!
//! ## Contract
//!
//! - `Fn() -> anyhow::Result<()>`: prints POSIX shell `export` lines for
//!   `__DEV__`, `__TRACK_DISPOSABLES__`, `__INCREMENT__` and `__LAND_DEFINES__`
//!   (the JSON map of every define table row), all resolved by
//!   `Common::Build::Dev`, `Common::Build::Increment` and
//!   `Common::Build::Define`.
//!
//! ## Limits
//!
//! - Prints shell syntax only; it does not write a file or spawn a build.

pub mod Fn;

pub mod Quote;
