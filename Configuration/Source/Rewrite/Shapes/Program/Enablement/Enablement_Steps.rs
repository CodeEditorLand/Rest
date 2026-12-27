//! # Rewrite::Shapes::Program::Enablement::Enablement_Steps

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

use Syntactic::TypeScript::Oxc::Allocator;
use Syntactic::TypeScript::Oxc::Ast::ast::{
	ArrayPatternElement,
	BindingPattern,
	CallExpression,
	Expression,
	ExpressionStatement,
	MemberExpression,
	NewExpression,
	ObjectPattern,
	VariableDeclaration,
};
use Syntactic::TypeScript::Traverse::{Visit, walk};
use Syntactic::TypeScript::Oxc::SourceType;

use crate::{
	Patch,
	Rewrite::Shapes::Program::{
		Contract::{
			Find::Enum as Find,
			Place::Enum as Place,
			Step::Struct as Step,
		},
		Enablement::{
			Enablement_Get::Const as Enablement_Get,
			Enablement_GetBoolean::Const as Enablement_GetBoolean,
			Enablement_GetNumber::Const as Enablement_GetNumber,
			Enablement_GetObject::Const as Enablement_GetObject,
			Enablement_Remove::Const as Enablement_Remove,
			Enablement_Store::Const as Enablement_Store,
		},
	},
};
