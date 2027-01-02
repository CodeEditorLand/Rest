//! # Test::Strip::CSS: CSS strip tests: imports, side-effect imports, bindings and parse errors

#[path = "CSS/CSSStringInACallIsLeftAlone.rs"]
pub mod CSSStringInACallIsLeftAlone;

#[path = "CSS/EveryCSSImportIsRewritten.rs"]
pub mod EveryCSSImportIsRewritten;

#[path = "CSS/ImportWithBindingsIsLeftAlone.rs"]
pub mod ImportWithBindingsIsLeftAlone;

#[path = "CSS/JavaScriptImportIsLeftAlone.rs"]
pub mod JavaScriptImportIsLeftAlone;

#[path = "CSS/ParseErrorIsRefused.rs"]
pub mod ParseErrorIsRefused;

#[path = "CSS/SideEffectCSSImportBecomesALoaderCall.rs"]
pub mod SideEffectCSSImportBecomesALoaderCall;
