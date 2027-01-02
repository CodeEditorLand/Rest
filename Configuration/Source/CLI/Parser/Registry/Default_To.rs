//! # Rest::CLI::Parser::Registry::Default_To: one private const-constructor helper leaf
//!
//! ## Contract
//!
//! - `Fn`: the former `Registry::Default_To` signature and body verbatim; sibling references resolve through leaf aliases.
//!
//! ## Limits
//!
//! - Leaf of the `Rest::CLI::Parser::Registry` router; registry data and CLI behavior are unchanged.

pub(super) const fn Fn(Flag: &'static Flag, Default: &'static str) -> Verb_Flag {
	Verb_Flag { Flag, Default: Some(Default), Required: false }
}

/// The default `Walk --Root` value.
pub const Default_Root: &str = ".";


use super::Required::Fn as Required;
use super::Default_Root::Const as Default_Root;
use super::Flag::Struct as Flag;
use super::Verb_Flag::Struct as Verb_Flag;

use std::fmt::Write as _;
