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


/// The programs and shapes for `platform/storage/common/storage.js`: the
/// disabled-extensions bridge (`store`/`remove`) and the storage overlay reads
/// (`get`/`getBoolean`/`getNumber`/`getObject`), one set over one module.
pub(crate) const Const:[Step; 6] = [
	Step {
		Find:Find::Method("store"),

		Place:Place::Before,

		Path:"Enablement/Store",

		Program:Enablement_Store,
	}
