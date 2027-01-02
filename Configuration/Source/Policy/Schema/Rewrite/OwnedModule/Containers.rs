//! # Policy::Schema::Rewrite::OwnedModule::Containers: wrap the rewrite-owned module rows as Container rows

// Wrap every rewrite-owned module as an `Container<Struct>`.
pub fn Fn() -> Vec<Container<Struct>>
{
	let Rows: [(&'static str, &'static str); 9] = [
		("Icon", "vs/platform/theme/browser/iconsStyleSheet.js"),
		("Icon", "vs/workbench/services/themes/browser/fileIconThemeData.js"),
		("Worker", "vs/editor/browser/services/editorWorkerService.js"),
		(
			"Worker",
			"vs/platform/profiling/electron-browser/profileAnalysisWorkerService.js",
		),
		("Worker", "vs/workbench/contrib/mediaPreview/browser/imageViewer.js"),
		(
			"Worker",
			"vs/workbench/contrib/notebook/browser/services/notebookWorkerServiceImpl.js",
		),
		(
			"Worker",
			"vs/workbench/services/extensions/browser/webWorkerExtensionHost.js",
		),
		(
			"Worker",
			"vs/workbench/services/languageDetection/browser/languageDetectionWorkerServiceImpl.js",
		),
		(
			"Worker",
			"vs/workbench/services/textMate/browser/backgroundTokenization/threadedBackgroundTokenizerFactory.js",
		),
	];

	Rows.into_iter()
		.map(|Row| {
			Wrap(
				format!("RewriteOwnedModule@{}:{}", Row.0, Row.1),
				Row,
				Rule_Of("Rewrite", "All"),
				Origin_Of("Rest.Rewrite.Resource"),
			)
		})
		.collect()
}

use Common::Notice::Container;
use Common::NoticeSupport::{Origin_Of, Rule_Of, Wrap};

use super::Kind::Struct;
