//! # Rewrite::Resource::Worker::Modules

/// The tree-relative caller modules this rewrite owns, for a live watch to
/// recompile from source before realising.
pub const Const:&[&str] = &[
	"vs/editor/browser/services/editorWorkerService.js",

	"vs/platform/profiling/electron-browser/profileAnalysisWorkerService.js",

	"vs/workbench/contrib/mediaPreview/browser/imageViewer.js",

	"vs/workbench/contrib/notebook/browser/services/notebookWorkerServiceImpl.js",

	"vs/workbench/services/extensions/browser/webWorkerExtensionHost.js",

	"vs/workbench/services/languageDetection/browser/languageDetectionWorkerServiceImpl.js",

	"vs/workbench/services/textMate/browser/backgroundTokenization/threadedBackgroundTokenizerFactory.js",
];

use Syntactic::TypeScript::{
	Oxc::{
		Allocator,
		Ast::ast::{Argument, Expression, NewExpression},
		GetSpan,
	},
	Traverse::{Visit, walk::walk_new_expression},
};

use crate::{
	Rewrite::Contract::{Outcome::Enum as Outcome, Witness::Fn as Witness},
};

use Syntactic::Text::Patch as Patch;
