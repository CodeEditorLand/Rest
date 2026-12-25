//! # Fact::Declaration::Schemas: the declarations VSCode's source makes, as typed contracts
//!
//! ## Contract
//!
//! - `From(<Text>, <Program>) -> Vec<Store::Contract::Schema::Type>`: every
//!   top-level interface, type alias, class or enum declaration with name,
//!   kind, line, members, heritage names and holes.
//! - `Declared(<Types>) -> Vec<Store::Contract::Schema::Type>`: the
//!   `vscode.d.ts` declaration inventory's interfaces, classes, enums and type
//!   aliases as `Store::Contract::Schema` rows with module `vscode.d.ts` and
//!   derivation `oxc:vscode-types-declared`.
//! - `MUST` record a member's `Kind` as `method` when its signature has a `(`
//!   before any `:` and `property` otherwise (mechanism: `MemberKind::Fn`).
//! - `MUST` flag a type text containing `extends `, `infer `, `keyof `, `typeof
//!   `, `: any` or ` any,` as a `Hole` with expected `Type` (mechanism:
//!   `Holes_Of`).
//! - Refuses a declaration kind other than interface, type, class or enum by
//!   emitting no schema (mechanism: `match` in `visit_declaration`).
//!
//! ## Limits
//!
//! - Does not filter test fixtures: every parsed declaration is collected.
//! - Does not resolve conditional, infer, keyof, typeof or `any` types; it
//!   records a hole instead.
//! - Leaves `ID`, `Module`, `Side` and `SourceSHA256` empty or `None` for the
//!   scan to fill.
//! - `Declared` rows carry names only: `Schema::Types` keeps no line, member or
//!   hole data, and events, namespaces, variables and functions are not mapped
//!   because `Store::Contract::Schema` kinds are interface, type, class and
//!   enum.
//!
//! Cohesive mechanism: `From` and `Collector` are one declaration visitor; the
//! slice, line, base, hole and member helpers run on its state.
//!
//! Because: boundaries, traits and typed holes need the declaration surface,
//! not just service ids; a hole is explicit evidence.

pub mod Collector;

pub mod Declared;

pub mod Declared_Type;

pub mod From;

pub mod MemberKind;

pub mod MemberName;
