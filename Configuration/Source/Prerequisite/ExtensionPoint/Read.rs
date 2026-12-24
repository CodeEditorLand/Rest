//! # Prerequisite::ExtensionPoint::Read: the public registry reads
//!
//! ## Contract
//!
//! - `Fn(Root: &Path) -> Result<Found, Vec<String>>`: walks `.ts` files below
//!   `<Root>` (excluding `.d.ts`), collects extension point names from
//!   `registerExtensionPoint` calls and resolves constant and parameter
//!   descriptors across the tree; returns names and the unresolved count.
//! - `JSON(Names: &BBTreeSet<String>, Eol: &str) -> String`: renders the names
//!   as the JSON array upstream commits, using `<Eol>`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod Fn;

pub mod JSON;
