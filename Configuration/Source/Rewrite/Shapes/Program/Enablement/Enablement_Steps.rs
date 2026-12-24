//! # Rewrite::Shapes::Program::Enablement::Enablement_Steps

use oxc_allocator::Allocator;
use oxc_ast::ast::ArrayPatternElement;
use oxc_ast::ast::BindingPattern;
use oxc_ast::ast::CallExpression;
use oxc_ast::ast::Expression;
use oxc_ast::ast::ExpressionStatement;
use oxc_ast::ast::MemberExpression;
use oxc_ast::ast::NewExpression;
use oxc_ast::ast::ObjectPattern;
use oxc_ast::ast::VariableDeclaration;
use oxc_ast_visit::Visit;
use oxc_ast_visit::walk;
use oxc_span::SourceType;

use crate::Patch;
use crate::Rewrite::Shapes::Program::Contract::Find::Enum as Find;
use crate::Rewrite::Shapes::Program::Contract::Place::Enum as Place;
use crate::Rewrite::Shapes::Program::Contract::Step::Struct as Step;
use crate::Rewrite::Shapes::Program::Enablement::Enablement_Store::Const as Enablement_Store;
use crate::Rewrite::Shapes::Program::Enablement::Enablement_Remove::Const as Enablement_Remove;
use crate::Rewrite::Shapes::Program::Enablement::Enablement_Get::Const as Enablement_Get;
use crate::Rewrite::Shapes::Program::Enablement::Enablement_GetBoolean::Const as Enablement_GetBoolean;
use crate::Rewrite::Shapes::Program::Enablement::Enablement_GetNumber::Const as Enablement_GetNumber;
use crate::Rewrite::Shapes::Program::Enablement::Enablement_GetObject::Const as Enablement_GetObject;


/// The programs and shapes for `platform/storage/common/storage.js`: the
/// disabled-extensions bridge (`store`/`remove`) and the storage overlay reads
/// (`get`/`getBoolean`/`getNumber`/`getObject`), one set over one module.
pub(crate) const Const:[Step; 6] = [
	Step {
		Find:Find::Method("store"),

		Place:Place::Before,

		Path:"Enablement/Store",

		Program:Enablement_Store,
	},
	Step {
		Find:Find::Method("remove"),

		Place:Place::Before,

		Path:"Enablement/Remove",

		Program:Enablement_Remove,
	},
	Step {
		Find:Find::Method("get"),

		Place:Place::Before,

		Path:"Enablement/Get",

		Program:Enablement_Get,
	},
	Step {
		Find:Find::Method("getBoolean"),

		Place:Place::Before,

		Path:"Enablement/GetBoolean",

		Program:Enablement_GetBoolean,
	},
	Step {
		Find:Find::Method("getNumber"),

		Place:Place::Before,

		Path:"Enablement/GetNumber",

		Program:Enablement_GetNumber,
	},
	Step {
		Find:Find::Method("getObject"),

		Place:Place::Before,

		Path:"Enablement/GetObject",

		Program:Enablement_GetObject,
	},
];
