//! # Fact::Member::StateFamilies: the VSCode state enums, as families
//!
//! ## Contract
//!
//! - `From(<Text>, <Program>) -> Vec<Store::Lifecycle::StateFamily::Type>`:
//!   every `const enum` whose name ends with `State`, `Phase`, `Kind`,
//!   `Reason`, `Mode` or `Constants`, with member names, line and name.
//! - `MUST` record members as the text before `=` trimmed of whitespace and a
//!   trailing comma, dropping empty names (mechanism: `Slice` + filter).
//! - Refuses a non-const enum or a name with no state suffix by emitting no row
//!   (mechanism: condition guard `It.r#const && Wanted`).
//!
//! ## Limits
//!
//! - Does not filter test fixtures.
//! - Leaves `Module` empty for the scan to fill.
//! - Parse failures are the caller's (`Fact::Scan`) responsibility.
//!
//! Because: the state families are the vocabulary the machine model speaks;
//! deriving them from source lets `Every_State_Enum_Is_Modelled` compare the
//! table against the source instead of trusting a hand list.

pub mod Collector;

pub mod From;

pub mod Wanted;
