//! # Rewrite::Shapes::Payload::Table::Sheet_Table


/// The stylesheet payload table.
pub(crate) const Const:[Sheet; 2] = [
	Sheet {
		Name:"EditorGPULayer",

		Owns:Editor_Owns,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_Editor_GPU,

		Text:Editor_GPU,
	},
	Sheet {
		Name:"TerminalGPULayer",

		Owns:Terminal_Owns,

		Marker:Store::Foundation::Vocabulary::Marker::Payload_Terminal_GPU,

		Text:Terminal_GPU,
	},
];

use std::borrow::Cow;
use std::path::Path;
use std::path::PathBuf;

use crate::Rewrite::Shapes::Program::Contract::Effect::Enum as Effect;
use crate::Rewrite::Shapes::Payload::Contract::Sheet::Struct as Sheet;
use crate::Rewrite::Shapes::Payload::Phase::Editor_GPU::Const as Editor_GPU;
use crate::Rewrite::Shapes::Payload::Live::Editor_Owns::Fn as Editor_Owns;
use crate::Rewrite::Shapes::Payload::Phase::Terminal_GPU::Const as Terminal_GPU;
use crate::Rewrite::Shapes::Payload::Live::Terminal_Owns::Fn as Terminal_Owns;
