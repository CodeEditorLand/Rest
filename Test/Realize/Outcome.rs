//! # Test::Realize::Outcome: realize outcome tests: bundled static CSS imports, unowned modules and startup without the loader construction

#[path = "Outcome/BundledProductKeepsItsStaticCSSImports.rs"]
pub mod BundledProductKeepsItsStaticCSSImports;

#[path = "Outcome/UnownedModuleIsNotOwned.rs"]
pub mod UnownedModuleIsNotOwned;

#[path = "Outcome/WorkbenchStartupWithoutTheLoaderConstructionIsRefused.rs"]
pub mod WorkbenchStartupWithoutTheLoaderConstructionIsRefused;
