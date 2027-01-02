//! # Rewrite::Shapes::Program::Contract::Sets: the module suffixes a program set owns: suffix, name, marker, steps

/// The module suffixes a program set owns: suffix, name, marker, steps.
pub(crate) const Const: [(&str, &str, &str, fn() -> &'static [Step]); 6] = [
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

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{
				ArrayPatternElement,
				BindingPattern,
				CallExpression,
				Expression,
				ExpressionStatement,
				MemberExpression,
				NewExpression,
				ObjectPattern,
				VariableDeclaration,
			},
			SourceType,
		},
		Traverse::{Visit, walk},
	},
};

use crate::Rewrite::Shapes::Program::{
	Checkpoint::Checkpoint::Fn as Checkpoint,
	Configure::{Configuration::Fn as Configuration, Drag::Fn as Drag},
	Contract::Step::ContractStepRow as Step,
	Enablement::Enablement::Fn as Enablement,
	Marker::{
		Checkpoint_Marker::Const as Checkpoint_Marker,
		Configuration_Marker::Const as Configuration_Marker,
		Drag_Marker::Const as Drag_Marker,
		Enablement_Marker::Const as Enablement_Marker,
	},
};
