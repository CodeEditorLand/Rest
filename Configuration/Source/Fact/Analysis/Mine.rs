//! # Fact::Analysis::Mine: unclaimed AST motifs, counted in the same single pass
//!
//! ## Contract
//!
//! - `Hit`: one motif occurrence in one module: `Motif` (callee name) and
//!   `Line`.
//! - `From(<Text>, &Program) -> Vec<Hit::MineHitRow>`: every call expression whose
//!   callee is an identifier or member property, whose name is not noise and
//!   whose first argument is a string literal or object expression, with its
//!   line.
//! - `MUST` drop noise names (shorter than 5 chars, `_`/`$`-prefixed or listed
//!   in `Noise`) and calls that do not declare a string or object argument
//!   (mechanism: `Is_Noise`/`Declares`).
//! - Refuses a call whose callee is not an identifier or a member property with
//!   no motif (mechanism: `Option`/`match`).
//!
//! ## Limits
//!
//! - A motif is only a callee name and line; no argument or receiver text is
//!   recorded.
//! - Aggregation into `Mined` rows and promotion/ignore decisions belong to the
//!   scan and the store, not this module.
//!
//! Because: a motif no `FactKind` claims is a candidate fact kind, so the scan
//! counts them in the same single pass.

pub mod Collector;

pub mod From;

pub mod Hit;

pub mod Is_Noise;

pub mod Noise;
