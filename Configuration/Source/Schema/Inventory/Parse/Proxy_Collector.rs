//! # Schema::Inventory::Parse::Proxy_Collector

/// Counts `createProxyIdentifier` call expressions.
pub(crate) struct Struct {

	pub(crate) Count:usize,
}

#[path = "Proxy_Collector/ImplVisit.rs"]
pub mod ImplVisit;

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use oxc_allocator::Allocator;

use oxc_ast::ast::{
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
};

use oxc_ast_visit::{Visit, walk};

use serde::{Deserialize, Serialize};

use crate::Schema::Collect::Key_Name::Fn as Key_Name;
