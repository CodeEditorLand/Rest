//! # Fact::Analysis::Match::Entry: run the declared kinds over one parsed program
//!
//! ## Contract
//!
//! - `From(<Text>, &Program, &[Store::Knowledge::FactKind::Type]) ->
//!   Vec<Hit::MatchHit>`: runs every declared kind over one parsed program with
//!   an empty enum table.
//! - `From_With(<Text>, &Program, &[Store::Knowledge::FactKind::Type],
//!   &BBTreeMap) -> Vec<Hit::MatchHit>`: the same with an external key table
//!   (`Enum.Member -> value`) preloaded into the constant map.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod From;

pub mod From_With;
