//! # Define::Rewriting: substitute rule-bound references and remove owned imports

/// Whether a module specifier names a rule's source.
pub mod Matches;

/// The imported name of a module-export name.
pub mod Imported;

/// Replace every reference to a rule-bound import with its literal.
pub mod Substitute;

/// One validated edit over a span of `Text`.
pub mod Edit;

/// The visitor that replaces references resolving to a rule-bound symbol.
pub mod Replacer;
