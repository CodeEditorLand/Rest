//! # Define::Folding::Const: a constant value the folder can reason about

/// A constant value the folder can reason about.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum FoldingConst {

	Bool(bool),

	Number(f64),

	Text(String),

	Null,

	Undefined,
}

pub mod Truthy;

pub mod Text;

pub mod Equal;
