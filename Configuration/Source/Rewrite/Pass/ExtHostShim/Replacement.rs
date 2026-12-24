//! # Rewrite::Pass::ExtHostShim::Replacement

use std::path::Path;
use std::path::PathBuf;


/// The replacement method head: skips the participant under the Wind shim.
pub(crate) const Const:&str = "\tasync participate(editorModel, context, _progress, token) {\n\t\t/* LAND_EXTHOST_SHIM_SAVE */\n\t\t// The Wind extension-host shim fakes the Ready/Initialized handshake\n\t\t// and cannot answer RPC; waiting for $participateInSave only burns the\n\t\t// 1750 ms timeout on every save.\n\t\tif (globalThis.__LAND_EXTHOST_SHIM__) {\n\t\t\treturn undefined;\n\t\t}\n\t\tif (!editorModel.textEditorModel || !shouldSynchronizeModel(editorModel.textEditorModel)) {";
