//! # Rewrite: the text rewrites that keep upstream modules resolving under Land
//!
//! ## Contract
//!
//! - `Witness() -> Placement`: the placement this product currently realises.
//! - `Outcome`: `Rewritten(Text)`, `AlreadyPresent`, or `Absent`.
//! - `Placement`: the application and extension paths, scheme and file-scheme
//!   facts the rewrites read.
//! - `MUST NOT` repeat deployment facts per rewrite: `Placement` is one value
//!   and `Witness` is the one product that realises it (mechanism: shared
//!   `Placement` value).
//! - Refuses a construction that is absent as `Absent`, so the caller can
//!   refuse the build rather than ship a module that resolves nowhere.
//! - Refuses a second rewrite: each family's marker is the evidence.
//!
//! ## Limits
//!
//! - Applies no rewrite itself; `Loader`, `Worker`, `Icon`, `OutputFolder` and
//!   `TextAreaFocus` own the five rewrites and `Program` owns the emitted
//!   shapes and program tables.
//!
//! Cohesive mechanism: `Outcome`, `Placement` and `Witness` are shared by the
//! five rewrite modules declared here; `Program` owns the emitted shapes.
//!
//! Because: upstream resolves its resources through a scheme and loader base
//! URL that Land serves from an origin under `/Static/Application/`.

pub mod Ast;

pub mod Contract;

pub mod Macro;

pub mod Pass;

pub mod Resource;

pub mod Shapes;

pub(crate) use Macro::{Compiled::Compiled, Script::Script};
