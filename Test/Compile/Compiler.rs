//! # Test::Compile::Compiler: compiler tests: JavaScript output, comments, source maps and generated-module formatting

#[path = "Compiler/CommentsFollowTheCompilerOption.rs"]
pub mod CommentsFollowTheCompilerOption;

#[path = "Compiler/CompileGeneratedEmitsModuleHeader.rs"]
pub mod CompileGeneratedEmitsModuleHeader;

#[path = "Compiler/CompileGeneratedFormatsAndStamps.rs"]
pub mod CompileGeneratedFormatsAndStamps;

#[path = "Compiler/CompileGeneratedRefusesSourceMap.rs"]
pub mod CompileGeneratedRefusesSourceMap;

#[path = "Compiler/CompileWritesJavascript.rs"]
pub mod CompileWritesJavascript;

#[path = "Compiler/SourceMapsAreAbsentByDefault.rs"]
pub mod SourceMapsAreAbsentByDefault;

#[path = "Compiler/SourceMapsAreWrittenWhenRequested.rs"]
pub mod SourceMapsAreWrittenWhenRequested;
