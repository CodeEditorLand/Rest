//! # Sequential::Witness: the one historic selection

/// The one historic selection, kept as a differential witness.
pub fn Fn() -> Vec<Selection> {
	vec![Selection {
		Entry: "workbench.desktop.main".to_string(),

		Module: "workbench/workbench.desktop.main.js".to_string(),
	}]
}

use super::Selection::SequentialSelectionRow as Selection;
