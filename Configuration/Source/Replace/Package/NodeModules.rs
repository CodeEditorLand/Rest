//! # Replace::Package::NodeModules: the witness rules

/// The witness rules: the four corrections for the witness layout.
pub fn Fn() -> Vec<Rule> { Rules(&Witness()) }

use crate::Replace::Literal::Rule::Struct as Rule;

use super::Rules::Fn as Rules;
use super::Witness::Fn as Witness;
