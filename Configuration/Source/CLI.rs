//! # CLI: the parser tree, the walk and the dispatch
//!
//! ## Contract
//!
//! - Declares the parser (`Root`, `Verb`, `Run`, `Version`) and the walk the
//!   default path runs (`Entry`, `Options`, `Parallel`, `Sequential`,
//!   `Summary`, `Walk`). `Verb::Enum` lists the verb surface (`Walk`,
//!   `Compile`, `Bundle`, `Watch`, `Land`, `Reach`, `Explore`, `Model`, `Fact`,
//!   `History`, `Server`, `Artifact`, `Provider`, `WorkbenchBundle`), which
//!   clap prints in `Rest --help`.
//! - `MUST` write out every command, long flag and value spelling explicitly;
//!   the parser is the single definition of the command surface.
//! - `MUST NOT` re-export a child: a caller names the leaf (`CLI::Walk::Fn`)
//!   (mechanism: `pub mod` declarations only).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Root` owns the clap parser,
//!   `Verb` owns the verb enum, `Run` owns the dispatcher and the walk modules
//!   own the default path.
//!
//! Schema index: `CLI` declares the parser tree and its dispatch.

pub mod Entry;

pub mod Options;

pub mod Parallel;

pub mod Root;

pub mod Run;

pub mod Sequential;

pub mod Summary;

pub mod Verb;

pub mod Version;

pub mod Walk;
