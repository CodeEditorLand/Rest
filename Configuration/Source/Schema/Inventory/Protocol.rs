//! # Schema::Inventory::Protocol: inventory of `extHost.protocol.ts` shapes and proxy calls

/// Inventory of `extHost.protocol.ts` shapes and proxy calls.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryProtocol {
	/// Exported top-level interfaces whose name ends with `Shape`.
	pub Shapes: usize,

	/// Names of those interfaces, in source order.
	pub Shape_Names: Vec<String>,

	/// Shape interface name -> exact `$` method names, in source order.
	pub Shape_Methods: BBTreeMap<String, Vec<String>>,

	/// Shape interface name -> rich parsed signatures for every `*Shape`
	/// interface (including `ExtHost*` and digit-suffixed `Shape2`).
	#[serde(default)]
	pub Shape_Signatures:
		BBTreeMap<String, crate::Schema::Protocol::Shape::Shape::ShapeShapeRow>,

	/// `$` method signatures inside those interfaces.
	pub Dollar_Methods: usize,

	/// `$register*` method signatures inside those interfaces.
	pub Register_Methods: usize,

	/// `createProxyIdentifier(...)` calls anywhere in the program.
	pub Proxy_Identifiers: usize,

	/// `MainContext` proxy shapes in declaration order; runtime numeric
	/// channel ids are 1-based indexes into this list.
	#[serde(default)]
	pub Proxy_Order: Vec<String>,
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
