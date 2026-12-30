//! # Fact::Scan::Cache::Config: Rest's name for the shared cache configuration
//!
//! ## Contract
//!
//! - `Hosted::FactScan::Configuration::Struct` is the shared configuration
//!   type: whether the cache is enabled, its `Directory` (holding the
//!   Store-owned `records.redb` cache database), its byte budget (`0` disables
//!   pruning), the semantic version every key carries (`Schema`,
//!   `Collector_Version`, `Record::Codec::Version`; the prune compares each
//!   record's envelope against it), the scan thread count (`0` = the
//!   process-wide rayon pool), and the bounded commit batch bounds
//!   (`Batch_Records`/`Batch_Bytes`, portable Hosted defaults).
//! - `From_Env::Fn()`: resolves the gate and every override from the
//!   environment with safe defaults: on (the typed environment accessor's
//!   default; an explicit false value disables),
//!   `<Hosted::Cache::Shared::Root>/fact-cache`, 512 MiB, the collector version
//!   and the global rayon pool.
//! - `MUST` keep the cache outside the committed tree: the default directory is
//!   `<main-workspace>/Target/build-reactor/fact-cache` shared by every
//!   worktree and agent of the checkout (or `$CARGO_TARGET_DIR/fact-cache`),
//!   both ignored build output.
//!
//! ## Limits
//!
//! - Reads the process environment on every call; nothing is cached
//!   process-wide, so tests and embedders pass an explicit `Struct`.
//! - An invalid numeric override falls back to the default rather than refusing
//!   the scan.

pub mod From_Env;
