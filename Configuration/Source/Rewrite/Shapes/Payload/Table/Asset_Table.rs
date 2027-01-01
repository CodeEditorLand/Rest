//! # Rewrite::Shapes::Payload::Table::Asset_Table

/// The standalone stylesheet assets, in declared order.
pub(crate) const Const: [Asset; 3] = [
	Asset {
		Name: "DisableLazyPaint",

		File: "vs/workbench/browser/media/land-disable-lazy-paint.css",

		Marker: Store::Foundation::Vocabulary::Marker::Payload_Lazy_Paint,

		Text: Disable_Lazy_Paint,

		UI: true,
	},
	Asset {
		Name: "WorkbenchInteractivity",

		File: "vs/workbench/browser/media/land-workbench-interactivity.css",

		Marker: Store::Foundation::Vocabulary::Marker::Payload_Interactivity,

		Text: Workbench_Interactivity,

		UI: true,
	},
	Asset {
		Name: "MacTitlebarOffset",

		File: "vs/workbench/browser/media/land-mac-titlebar-offset.css",

		Marker: Store::Foundation::Vocabulary::Marker::Payload_Mac_Titlebar,

		Text: Mac_Titlebar_Offset,

		UI: false,
	},
];

use crate::Rewrite::Shapes::Payload::{
	Contract::Asset::ContractAssetRow as Asset,
	Phase::{
		Disable_Lazy_Paint::Const as Disable_Lazy_Paint,
		Mac_Titlebar_Offset::Const as Mac_Titlebar_Offset,
		Workbench_Interactivity::Const as Workbench_Interactivity,
	},
};
