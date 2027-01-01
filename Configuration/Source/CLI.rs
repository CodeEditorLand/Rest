//! # CLI: the parser tree, the walk and the dispatch
//!
//! ## Contract
//!
//! - Declares the parser (`Parser::Root`, `Parser::Verb`, `Parser::Version`)
//!   and the walk the default path runs (`Path::Entry`, `Path::Options`,
//!   `Path::Parallel`, `Path::Sequential`, `Path::Summary`, `Path::Walk`).
//!   `Verb::ParserVerbEnum` lists the verb surface (`Walk`, `Compile`,
//!   `Bundle`, `Watch`, `Land`, `Reach`, `Explore`, `Model`, `Fact`, `History`,
//!   `Server`, `Artifact`, `Provider`, `WorkbenchBundle`, `Completions`), which
//!   clap prints in `Rest --help`.
//! - `Parser::Registry` is the typed verb/flag registry: every flag, short,
//!   alias, default, closed value set, completion candidate and script contract
//!   is one row; `Completions` prints shell completions from it.
//! - `MUST` write out every command, long flag and value spelling explicitly;
//!   the parser is the single definition of the command surface.
//! - `MUST NOT` re-export a child: a caller names the leaf
//!   (`CLI::Path::Walk::Fn`) (mechanism: `pub mod` declarations only).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Parser::Root` owns the clap
//!   parser, `Parser::Verb` owns the verb enum, `Run` owns the dispatcher and
//!   the walk modules own the default path.
//!
//! Schema index: `CLI` declares the parser tree and its dispatch.

pub mod Parser;

pub mod Path;

pub mod Run;
