//! # Schema::Inventory::Shape_Digits: whether `Name` ends with `Shape` followed by one or more ASCII digits

/// Whether `Name` ends with `Shape` followed by one or more ASCII digits.
pub(crate) fn Fn(Name: &str) -> bool {
	let Trimmed = Name.trim_end_matches(|Each: char| Each.is_ascii_digit());

	Trimmed.len() < Name.len() && Trimmed.ends_with("Shape")
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::ast::{
			BindingPattern,
			CallExpression,
			Declaration,
			Expression,
			Statement,
			TSModuleBlock,
			TSNamespaceDeclaration,
			TSNamespaceDeclarationBody,
			TSSignature,
			VariableDeclarationKind,
		},
	},
	Traverse::{Visit, walk},
};
use serde::{Deserialize, Serialize};

use crate::Schema::Collect::Key_Name::Fn as Key_Name;
