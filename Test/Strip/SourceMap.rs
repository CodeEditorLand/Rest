//! # Test::Strip::SourceMap: source-map strip tests: comment-only modules, dangling comments and existing maps

#[path = "SourceMap/CommentOnlyModuleBecomesOneNewline.rs"]
pub mod CommentOnlyModuleBecomesOneNewline;

#[path = "SourceMap/DanglingSourceMapCommentIsRemoved.rs"]
pub mod DanglingSourceMapCommentIsRemoved;

#[path = "SourceMap/ModuleWithoutACommentIsLeftAlone.rs"]
pub mod ModuleWithoutACommentIsLeftAlone;

#[path = "SourceMap/SourceMapCommentStaysWhenTheMapExists.rs"]
pub mod SourceMapCommentStaysWhenTheMapExists;
