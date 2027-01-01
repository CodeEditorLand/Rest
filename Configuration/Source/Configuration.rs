//! # Configuration: the typed options every pass reads
//!
//! ## Contract
//!
//! - Declares the option shapes of the crate: the compile request
//!   (`Request::Compile`), the compiler's own options (`Request::Compiler`),
//!   the profile (`Request::Profile`) and the effective declaration
//!   (`Request::Effective`), and the per-stage options the parser, transformer,
//!   generator, bundler, NLS and worker passes read (`Stage::Parse`,
//!   `Stage::Transform`, `Stage::Generate`, `Stage::Bundle`, `Stage::NLS`,
//!   `Stage::Worker`), plus `ModuleFormat`.
//! - `MUST` keep one shape per question and one spelling of a module format:
//!   `ModuleFormat::ConfigurationModuleFormat` is the only module-format type the compiler accepts
//!   (mechanism: type).
//! - `MUST` keep a shape's defaults in the `Default` impl beside the struct
//!   that owns the field, and derive stage options from the compiler's options
//!   (`Parse::Fn`, `Transform::Fn`, `Generate::Fn`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: deriving a stage's options from the compiler's options in one
//! place keeps an option from being defaulted in one pass and patched in
//! another.

/// The closed set of module formats the generator can emit.
pub mod ModuleFormat;

pub mod Request;

pub mod Stage;
