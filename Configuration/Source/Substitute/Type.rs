//! # Substitute::Type: the shape one module substitution has
//!
//! ## Contract
//!
//! - `ExportBinding`: one exported name before (`Original`) and after
//!   (`Replacement`) substitution.
//! - `Substitution`: the identity, original module, provider module, export
//!   bindings, `IncludeDefault`, `Service` token and `Surface` of one
//!   replacement.
//! - `Surface`: `Export` when the module is consumed through its exports, or
//!   `Registration` when its effect is a registration or initialisation.
//! - `Materialization`: `Ok { Specifier, Source }` or `Refused { Reason }`.
//! - `MUST NOT` declare a relative specifier: placement computes it from the
//!   two module identities (mechanism: no such field).
//!
//! ## Limits
//!
//! - Does not validate module paths, exports or defaults; `Materialize` and
//!   `Infer` own those checks.
//! - Is not a boolean kind: whether a substitution is realisable is the
//!   `Materialization` `Materialize::Fn` returns.

pub mod ExportBinding;

pub mod Substitution;

pub mod Surface;

pub mod Materialization;
