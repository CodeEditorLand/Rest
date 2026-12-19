//! # Configuration: the typed options every pass reads
//!
//! ## Contract
//!
//! - Declares the option shapes of the crate: the compile request (`Compile`),
//!   the compiler's own options (`Compiler`), and the per-stage options the
//!   parser, transformer, generator, bundler, NLS and worker passes read
//!   (`Parse`, `Transform`, `Generate`, `Bundle`, `NLS`, `Worker`), plus
//!   `Effective`, `ModuleFormat` and `Profile`.
//! - `MUST` keep one shape per question and one spelling of a module format:
//!   `ModuleFormat::Enum` is the only module-format type the compiler accepts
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

/// The bundler options.
pub mod Bundle;

/// What the `compile` verb asks for.
pub mod Compile;

/// The compiler's own options.
pub mod Compiler;

/// The upstream declaration a tree carries, with each value's origin.
pub mod Effective;

/// The code generator options.
pub mod Generate;

/// The closed set of module formats the generator can emit.
pub mod ModuleFormat;

/// The localization options.
pub mod NLS;

/// The parser options.
pub mod Parse;

/// The compiler options one tree is compiled under, with its declaration.
pub mod Profile;

/// The transformer options.
pub mod Transform;

/// The worker options.
pub mod Worker;
