//! # Schema::Inventory::Protocol


/// Inventory of `extHost.protocol.ts` shapes and proxy calls.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Struct {
	/// Exported top-level interfaces whose name ends with `Shape`.
	pub Shapes:usize,

	/// Names of those interfaces, in source order.
	pub Shape_Names:Vec<String>,

	/// Shape interface name -> exact `$` method names, in source order.
	pub Shape_Methods:BBTreeMap<String, Vec<String>>,

	/// Shape interface name -> rich parsed signatures for every `*Shape`
	/// interface (including `ExtHost*` and digit-suffixed `Shape2`).
	#[serde(default)]
	pub Shape_Signatures:BBTreeMap<String, crate::Schema::Protocol::Shape::Shape::Struct>,

	/// `$` method signatures inside those interfaces.
	pub Dollar_Methods:usize,

	/// `$register*` method signatures inside those interfaces.
	pub Register_Methods:usize,

	/// `createProxyIdentifier(...)` calls anywhere in the program.
	pub Proxy_Identifiers:usize,

	/// `MainContext` proxy shapes in declaration order; runtime numeric
	/// channel ids are 1-based indexes into this list.
	#[serde(default)]
	pub Proxy_Order:Vec<String>,
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use oxc_allocator::Allocator;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Declaration;
use oxc_ast::ast::Expression;
use oxc_ast::ast::Statement;
use oxc_ast::ast::TSModuleBlock;
use oxc_ast::ast::TSNamespaceDeclaration;
use oxc_ast::ast::TSNamespaceDeclarationBody;
use oxc_ast::ast::TSSignature;
use oxc_ast::ast::VariableDeclarationKind;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use serde::Deserialize;
use serde::Serialize;

use crate::Schema::Collect::Key_Name::Fn as Key_Name;
