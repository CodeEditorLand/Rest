//! # Test::Rewrite::Resource::Loader: loader

#[path = "Loader/BaseURLFollowsThePlacement.rs"]
pub mod BaseURLFollowsThePlacement;

#[path = "Loader/BaseURLIsRewritten.rs"]
pub mod BaseURLIsRewritten;

#[path = "Loader/DifferentURLIsAbsent.rs"]
pub mod DifferentURLIsAbsent;

#[path = "Loader/MissingConstructionIsAbsent.rs"]
pub mod MissingConstructionIsAbsent;

#[path = "Loader/ParseErrorIsRefused.rs"]
pub mod ParseErrorIsRefused;

#[path = "Loader/SecondRunIsAlreadyPresent.rs"]
pub mod SecondRunIsAlreadyPresent;
