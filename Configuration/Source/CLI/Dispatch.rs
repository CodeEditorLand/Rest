//! # CLI::Dispatch: the one entry into the verbs
//!
//! ## Contract
//!
//! - `Fn() -> Result<()>`: reads the process arguments once through
//!   `Command::Fn` and hands them to `Match::Fn`.
//! - `MUST` be the only place that reads the process arguments.
//! - Refuses a verb error by returning it (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - It owns no verb body; `Match` owns the branch and each verb module owns
//!   its own operation.

use anyhow::Result;

use crate::CLI::Command;

pub mod Artifact;

pub mod Compile;

pub mod Fact;

pub mod FactTable;

pub mod Match;

pub mod Model;

pub mod Options;

pub mod Reach;

pub mod Explore;

pub mod Record;

pub mod Server;

pub mod Store;

pub mod Watch;

/// Run the verb the process asked for.
pub async fn Fn() -> Result<()> { Match::Fn(Command::Fn()).await }
