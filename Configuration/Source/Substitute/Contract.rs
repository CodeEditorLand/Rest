//! # Substitute::Contract: the substitution contracts as typed data
//!
//! ## Contract
//!
//! - `Service::ElectronIPCMainProcessService::Fn() ->
//!   Type::Substitution::TypeSubstitution` and sibling constructors: one
//!   contract per replaced upstream service, each naming its original module,
//!   provider module, exports, `Service` token and `Surface`.
//! - `Registry::Registry::Fn() -> Vec<Type::Substitution::TypeSubstitution>`:
//!   every contract in this module, in the order they are listed.
//! - `Registry::Realised::Fn() -> Vec<Type::Substitution::TypeSubstitution>`:
//!   the contracts Rest ships a real provider for and `Substitute::Install`
//!   places
//!   - telemetry, both workbench update variants and the extension gallery.
//! - `Registry::Witness::Fn(<EditorRoot>) -> Vec<(String, bool)>`: whether each
//!   contract's original module exists under `src/vs/` as `.ts` or `.js`.
//! - `Registry::ForService::Fn(<Token>) ->
//!   Vec<Type::Substitution::TypeSubstitution>`: the contracts whose `Service`
//!   token equals `<Token>`.
//! - `MUST NOT` guess a provider or a default export: every module path and
//!   `IncludeDefault` is the value the contract declares.
//! - `MUST NOT` order the contracts: `Registry` is a list and the caller
//!   chooses which contracts a product enables.
//! - `Schema::SubstitutionKind` projects the declared and realised contract
//!   sets as `Common::Notice::Kind` + `Container<SubstitutionKind>` rows;
//!   `Registry` remains the only constructor of contract rows.
//!
//! ## Limits
//!
//! - Does not select or materialise a contract: `Select` and `Materialize` own
//!   those operations.
//! - `Witness` checks file existence only, not module content; an absent
//!   original module is not evidence about the upstream revision.

pub mod Service;

pub mod Search;

pub mod Scanner;

pub mod Registry;

pub mod Schema;
