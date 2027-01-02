//! # Test::Define::Rules: define rule tests: variant scoping, global, platform and product freezes, and member reads

#[path = "Rules/RulesAreScopedToTheRequestedVariant.rs"]
pub mod RulesAreScopedToTheRequestedVariant;

#[path = "Rules/RulesReadsGlobalDefineFreezes.rs"]
pub mod RulesReadsGlobalDefineFreezes;

#[path = "Rules/RulesReadsPlatformFreezesAndFoldsARelativeImport.rs"]
pub mod RulesReadsPlatformFreezesAndFoldsARelativeImport;

#[path = "Rules/RulesReadsProductFreezesAndFoldsAMemberRead.rs"]
pub mod RulesReadsProductFreezesAndFoldsAMemberRead;
