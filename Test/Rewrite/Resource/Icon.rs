//! # Test::Rewrite::Resource::Icon: icon rewrite tests: placement chains, icon themes, stylesheets and unrelated modules

#[path = "Icon/ChainFollowsThePlacement.rs"]
pub mod ChainFollowsThePlacement;

#[path = "Icon/IconThemeChainFollowsItsJoin.rs"]
pub mod IconThemeChainFollowsItsJoin;

#[path = "Icon/StylesheetChainFollowsTheJoin.rs"]
pub mod StylesheetChainFollowsTheJoin;

#[path = "Icon/UnrelatedModuleIsAbsent.rs"]
pub mod UnrelatedModuleIsAbsent;
