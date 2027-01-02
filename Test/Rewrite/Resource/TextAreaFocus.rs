//! # Test::Rewrite::Resource::TextAreaFocus: text-area-focus rewrite tests: absent anchors, stale DOM focus and second runs

#[path = "TextAreaFocus/TextAreaFocusAnchorAbsentIsReported.rs"]
pub mod TextAreaFocusAnchorAbsentIsReported;

#[path = "TextAreaFocus/TextAreaFocusReconcilesStaleDomFocus.rs"]
pub mod TextAreaFocusReconcilesStaleDomFocus;

#[path = "TextAreaFocus/TextAreaFocusSecondRunIsAlreadyPresent.rs"]
pub mod TextAreaFocusSecondRunIsAlreadyPresent;
