//! # Test::Artifact::Operation: artifact operation tests: candidate order, copies, conflicts, missing sources and recursive trees

#[path = "Operation/ChangedSizeIsPublished.rs"]
pub mod ChangedSizeIsPublished;

#[path = "Operation/FirstExistingCandidateWins.rs"]
pub mod FirstExistingCandidateWins;

#[path = "Operation/ForceFalseIsAConflict.rs"]
pub mod ForceFalseIsAConflict;

#[path = "Operation/FreshDestinationIsUnchanged.rs"]
pub mod FreshDestinationIsUnchanged;

#[path = "Operation/MissingSourcesAreMissing.rs"]
pub mod MissingSourcesAreMissing;

#[path = "Operation/RecursiveTreeIsCopied.rs"]
pub mod RecursiveTreeIsCopied;
