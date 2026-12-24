//! # Prerequisite::ExtensionPoint: the extension point registry
//!
//! ## Contract
//!
//! - `Read::Fn(Root: &Path) -> Result<Found, Vec<String>>`: walks `.ts` files
//!   below `<Root>` (excluding `.d.ts`), collects extension point names from
//!   `registerExtensionPoint` calls and resolves constant and parameter
//!   descriptors across the tree; returns names and the unresolved count.
//! - `Read::JSON(Names: &BBTreeSet<String>, Eol: &str) -> String`: renders the
//!   names as the JSON array upstream commits, using `<Eol>`.
//! - `MUST` collect from the syntax tree, not a text scan (mechanism: OXC
//!   `Visit` over each file).
//! - `MUST` count an unresolved descriptor or non-literal registration in
//!   `Found.Unresolved` rather than dropping it (mechanism: `Unresolved += 1`).
//! - Refuses a tree with no TypeScript sources as `Err(Vec<String>)`
//!   (mechanism: `Result`/`match`).
//! - Refuses a descriptor name that is not a string literal, a constant object
//!   literal, or a parameter whose call sites supply a literal or member name:
//!   it yields no name and increments `Unresolved` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not compare against the committed `extensionPoints.json`; the caller
//!   does that.
//! - A file that fails to parse is skipped; a read failure in the second pass
//!   returns an empty per-file collector.
//! - `Fn` does not validate that call-site resolution found every registration;
//!   unresolved cases are only counted.
//!
//! Cohesive mechanism: `Found`, `Fn`, `JSON`, `Collector` and the private
//! helpers share the two-pass constant and call-site resolution; splitting
//! would separate a registration from its descriptor.
//!
//! Because: a descriptor is declared in one module, registered in a second and
//! supplied by call sites in a third, so one collector spans the tree.

pub mod Contract;

pub mod Index;

pub mod Read;

pub mod Visit;
