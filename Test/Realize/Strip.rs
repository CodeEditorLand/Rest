//! # Test::Realize::Strip: realize strip tests: CSS imports become loader calls and dangling source maps are removed

#[path = "Strip/CSSImportBecomesALoaderCall.rs"]
pub mod CSSImportBecomesALoaderCall;

#[path = "Strip/DanglingSourceMapIsRemoved.rs"]
pub mod DanglingSourceMapIsRemoved;
