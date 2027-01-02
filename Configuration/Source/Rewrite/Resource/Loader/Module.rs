//! # Rewrite::Resource::Loader::Module: the module this operation owns, from the shared bundle-entry owner

/// The module this operation owns, from the shared bundle-entry owner.
pub const Const: &str = Common::Bundle::Workbench::Entries::Electron::Const;

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{Argument, Expression, NewExpression},
			GetSpan,
		},
		Traverse::{Visit, walk::walk_new_expression},
	},
};

use crate::Rewrite::Contract::{
	Outcome::ContractOutcomeEnumType as Outcome,
	Placement::ContractPlacementRow as Placement,
	Witness::Fn as Witness,
};
