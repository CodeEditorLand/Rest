//! # CLI::Dispatch: the one entry into the verbs
//!
//! ## What this is
//!
//! Reads the process arguments once and hands them to `Dispatch::Match::Fn`.
//!
//! ## Why it exists
//!
//! The parser and the verbs live in one crate, so the dispatcher is the only
//! place that can see both. Putting the branch here means a new verb is one
//! arm, not a second entry point.
//!
//! ## What it refuses
//!
//! - A second parse: `Command::Fn` is called once and its matches flow down.
//! - A second dispatcher: `Fn` is the only place that reads the process
//!   arguments.

use anyhow::Result;

use crate::CLI::Command;

pub mod Artifact;

pub mod Compile;

pub mod Facts;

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
