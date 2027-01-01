//! # Configuration::Request::Effective::Merge: copy a document's declared options
//!
//! ## Contract
//!
//! - `Fn(&mut Declared, &serde_json::Value)`: copies the string- and
//!   boolean-valued options a document declares, keeping the existing value
//!   when absent.
//!
//! ## Limits
//!
//! - Only the options listed on `Declared` are copied.

/// Copy the string-valued options a document declares.
pub(super) fn Fn(Settings: &mut Declared, Document: &serde_json::Value) {
	let Options =
		R!(Take_Some_Or(R!(Document |> Key("compilerOptions")), Each, {
			return;
		}));

	Settings.Target = Text::Fn(Options, "target").or(Settings.Target.clone());

	Settings.Module = Text::Fn(Options, "module").or(Settings.Module.clone());

	Settings.ModuleResolution = Text::Fn(Options, "moduleResolution")
		.or(Settings.ModuleResolution.clone());

	Settings.ExperimentalDecorators =
		Flag::Fn(Options, "experimentalDecorators")
			.or(Settings.ExperimentalDecorators);

	Settings.UseDefineForClassFields =
		Flag::Fn(Options, "useDefineForClassFields")
			.or(Settings.UseDefineForClassFields);

	Settings.SourceMap = Flag::Fn(Options, "sourceMap").or(Settings.SourceMap);

	Settings.RemoveComments =
		Flag::Fn(Options, "removeComments").or(Settings.RemoveComments);

	Settings.JSX = Text::Fn(Options, "jsx").or(Settings.JSX.clone());
}

use super::{Flag, Model::Declared::ModelDeclaredRow as Declared, Text};
