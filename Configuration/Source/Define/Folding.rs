//! # Define::Folding: fold constant-tested branches and constant expressions

/// Fold constant-tested branches and constant expressions to a fixed point.
pub mod Fold;

/// One fold pass over one text.
pub mod Fold_Once;

/// A constant value the folder can reason about.
pub mod Const;

/// Evaluate an expression to a constant, when every operand is one.
pub mod Constant;

/// The visitor that replaces a constant-tested branch or constant expression.
pub mod Folder;
