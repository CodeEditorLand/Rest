//! # Rewrite::Shapes::Program::Contract::Sets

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
		Checkpoint::Checkpoint::Fn as Checkpoint,
		Configure::{Configuration::Fn as Configuration, Drag::Fn as Drag},
		Contract::Step::Struct as Step,
		Enablement::Enablement::Fn as Enablement,
		Marker::{
			Checkpoint_Marker::Const as Checkpoint_Marker,
			Configuration_Marker::Const as Configuration_Marker,
			Drag_Marker::Const as Drag_Marker,
			Enablement_Marker::Const as Enablement_Marker,
		},
	},
};
