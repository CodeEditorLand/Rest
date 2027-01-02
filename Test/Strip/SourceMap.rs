//! # Test::Strip::SourceMap: source map

#[path = "SourceMap/CommentOnlyModuleBecomesOneNewline.rs"]
pub mod CommentOnlyModuleBecomesOneNewline;

#[path = "SourceMap/DanglingSourceMapCommentIsRemoved.rs"]
pub mod DanglingSourceMapCommentIsRemoved;

#[path = "SourceMap/ModuleWithoutACommentIsLeftAlone.rs"]
pub mod ModuleWithoutACommentIsLeftAlone;

#[path = "SourceMap/SourceMapCommentStaysWhenTheMapExists.rs"]
pub mod SourceMapCommentStaysWhenTheMapExists;
