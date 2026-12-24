//! # Rewrite::Shapes::Program::Contract::Sets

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
use crate::Rewrite::Shapes::Program::Contract::Step::Struct as Step;
use crate::Rewrite::Shapes::Program::Marker::Checkpoint_Marker::Const as Checkpoint_Marker;
use crate::Rewrite::Shapes::Program::Marker::Enablement_Marker::Const as Enablement_Marker;
use crate::Rewrite::Shapes::Program::Marker::Configuration_Marker::Const as Configuration_Marker;
use crate::Rewrite::Shapes::Program::Marker::Drag_Marker::Const as Drag_Marker;
use crate::Rewrite::Shapes::Program::Checkpoint::Checkpoint::Fn as Checkpoint;
use crate::Rewrite::Shapes::Program::Enablement::Enablement::Fn as Enablement;
use crate::Rewrite::Shapes::Program::Configure::Configuration::Fn as Configuration;
use crate::Rewrite::Shapes::Program::Configure::Drag::Fn as Drag;


/// The module suffixes a program set owns: suffix, name, marker, steps.
pub(crate) const Const:[(&str, &str, &str, fn() -> &'static [Step]); 6] = [
	(
		"workbench/electron-browser/desktop.main.js",
		"checkpoint",
		Checkpoint_Marker,
		Checkpoint,
	),
	(
		"platform/storage/common/storage.js",
		"storage",
		Enablement_Marker,
		Enablement,
	),
	(
		"platform/configuration/common/configurationService.js",
		"configuration",
		Configuration_Marker,
		Configuration,
	),
	(
		"workbench/services/configuration/browser/configurationService.js",
		"configuration",
		Configuration_Marker,
		Configuration,
	),
	(
		"workbench/browser/parts/titlebar/titlebarPart.js",
		"drag",
		Drag_Marker,
		Drag,
	),
	("sessions/browser/parts/titlebarPart.js", "drag", Drag_Marker, Drag),
];
