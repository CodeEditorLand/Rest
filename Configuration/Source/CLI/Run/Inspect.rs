//! # CLI::Run::Inspect: the verbs that inspect the derived facts and model
//!
//! ## Contract
//!
//! - `Explore`: the `Explore` verb.
//! - `Fact`: the `Fact` verb.
//! - `History`: the `History` verb.
//! - `Model`: the `Model` verb.
//! - `Reach`: the `Reach` verb.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Explore;

pub mod Fact;

pub mod History;

pub mod Model;

pub mod Reach;
