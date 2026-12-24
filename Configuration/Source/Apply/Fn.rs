//! # Apply::Fn: apply every moved family to every source module under Root, unbundled

/// Apply every moved family to every source module under `Root`, unbundled.
pub fn Fn(Root:&Path, Contracts:&[Type::Substitution::Struct]) -> Report {
	Configured(
		Root,
		&Policy {
			Bundled:false,

			Configure:&[],

			Contracts,

			Defines:&[],

			Disable:&[],

			Drag:None,

			Sequential:&[],

			Services:&[],

			Skip:false,

			SkipUI:false,
		},
	)
}

use std::path::Path;

use crate::Substitute::Type;

use super::Configured::Fn as Configured;
use super::Policy::Struct as Policy;
use super::Report::Struct as Report;
