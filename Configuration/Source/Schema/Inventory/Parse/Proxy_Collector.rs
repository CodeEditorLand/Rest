//! # Schema::Inventory::Parse::Proxy_Collector: counts `createProxyIdentifier` call expressions

/// Counts `createProxyIdentifier` call expressions.
pub(crate) struct ParseProxy_Collector {
	pub(crate) Count: usize,
}

#[path = "Proxy_Collector/ImplVisit.rs"]
pub mod ImplVisit;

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
