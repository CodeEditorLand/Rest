//! # Rewrite::Pass::ExtHostShim::Original


/// The compiled `participate` anchor: the upstream method text the rewrite
/// extends.
pub(crate) const Const:&str = "\tasync participate(editorModel, context, _progress, token) {\n\t\tif (!editorModel.textEditorModel || !shouldSynchronizeModel(editorModel.textEditorModel)) {";

use std::path::Path;
use std::path::PathBuf;
