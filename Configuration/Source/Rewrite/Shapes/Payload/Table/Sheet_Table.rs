//! # Rewrite::Shapes::Payload::Table::Sheet_Table: the stylesheet payload table

/// The stylesheet payload table.
pub(crate) const Const: [Sheet; 2] = [
	Sheet {
		Name: "EditorGPULayer",

		Owns: Editor_Owns,

		Marker:
			Store::Foundation::Vocabulary::Marker::Payload_Editor_GPU::Const,

		Text: Editor_GPU,
	},
	Sheet {
		Name: "TerminalGPULayer",

		Owns: Terminal_Owns,

		Marker:
			Store::Foundation::Vocabulary::Marker::Payload_Terminal_GPU::Const,

		Text: Terminal_GPU,
	},
];

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::{
		Contract::Sheet::ContractSheet as Sheet,
		Live::{
			Editor_Owns::Fn as Editor_Owns,
			Terminal_Owns::Fn as Terminal_Owns,
		},
		Phase::{
			Editor_GPU::Const as Editor_GPU,
			Terminal_GPU::Const as Terminal_GPU,
		},
	},
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
