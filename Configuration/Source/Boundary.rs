//! # LibraryRest::Boundary: the product-plane boundary gate
//!
//! ## Contract
//!
//! - Delegates every rule to `Common::Boundary`: `FORBIDDEN_TOKENS`,
//!   `FORBIDDEN_DEPS`, `Scan::Scan_Text::Fn`, `Scan::Deps_Of::Fn`,
//!   `Scan::Facades_Of::Fn`, `Summary`, `Report::Fn` and `Check::Fn`.
//! - `Report::Fn(RestRoot)` scans the Rest tree with the silent-null scan
//!   enabled; `Check::Fn(RestRoot)` refuses as `rest_boundary refused:
//!   <detail>`.
//! - `MUST NOT` read a source key to decide.
//!
//! ## Limits
//!
//! - Scans text, not a Rust AST; `//` comments outside string and char literals
//!   are stripped.
//! - Rest has no generated tree; the gate does not read Water ledgers.

/// Product-plane boundary report.
pub mod Summary;

/// Research/driver artifacts the product plane must never reference.
pub mod ForbiddenTokens;

/// Research/driver crates a product Element must never depend on.
pub mod ForbiddenDeps;

/// Boundary text and manifest scanners.
pub mod Scan;

/// Builds the boundary report for the Rest tree.
pub mod Report;

/// Hard boundary gate for the Rest tree.
pub mod Check;
