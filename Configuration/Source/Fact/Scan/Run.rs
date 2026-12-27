//! # Fact::Scan::Run: the single-pass walk entry points
//!
//! ## Contract
//!
//! - `Fn(<Paths>) -> anyhow::Result<Outcome::Struct>`: derives every fact from
//!   one walk of the upstream source with the default fact kinds.
//! - `With(<Paths>, <Kinds>) -> anyhow::Result<Outcome::Struct>`: the same walk
//!   with the given declared kinds plus any promoted from the store.
//! - `With::Configured(<Paths>, <Kinds>, <CacheConfig>)`: the same walk with an
//!   explicit per-file cache configuration and typed `Stats` on the outcome.
//! - `Source`: one candidate file's path, walk-relative name, the text read
//!   once for both the symbol pre-pass and the per-file collector, and the
//!   content SHA-256 computed once from that text.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Fn;

pub mod Source;

pub mod With;
