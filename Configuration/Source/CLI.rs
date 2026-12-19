//! # CLI: the command surface, the walk and the dispatch
//!
//! ## Contract
//!
//! - Declares the command surface (`Command`), the dispatcher (`Dispatch`), and
//!   the walk the default path runs (`Entry`, `Options`, `Parallel`,
//!   `Sequential`, `Summary`, `Walk`).
//! - `MUST` state every external long flag explicitly; `--input`, `--output`,
//!   `--target` and `--module` are a contract with `run_tests.sh`.
//! - `MUST NOT` re-export a child: a caller names the leaf (`CLI::Walk::Fn`)
//!   (mechanism: `pub mod` declarations only).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Command` owns the clap surface,
//!   `Dispatch` owns the verb branch and the walk modules own the default path.
//!
//! Schema index: `CLI` declares the command surface and its dispatch.

pub mod Command;

pub mod Dispatch;

pub mod Entry;

pub mod Options;

pub mod Parallel;

pub mod Sequential;

pub mod Summary;

pub mod Walk;
