//! # Test::Strip::CSSInline: css inline

#[path = "CSSInline/InlineCSSEmbedsTheStylesheet.rs"]
pub mod InlineCSSEmbedsTheStylesheet;

#[path = "CSSInline/MissingStylesheetFallsBackToTheLoader.rs"]
pub mod MissingStylesheetFallsBackToTheLoader;

#[path = "CSSInline/NoCSSImportIsUnchanged.rs"]
pub mod NoCSSImportIsUnchanged;

#[path = "CSSInline/QuotesInTheStylesheetAreEscaped.rs"]
pub mod QuotesInTheStylesheetAreEscaped;

#[path = "CSSInline/RelativeURLIsRebasedToTheApplicationRoot.rs"]
pub mod RelativeURLIsRebasedToTheApplicationRoot;
