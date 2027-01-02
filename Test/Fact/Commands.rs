//! # Test::Fact::Commands: command collector tests: registration forms, referenced command sets, call sites and poisoned input

#[path = "Commands/ConstResolvedCommandLineIsCallSiteAndAliasRead.rs"]
pub mod ConstResolvedCommandLineIsCallSiteAndAliasRead;

#[path = "Commands/CollectorCoversRegistrationForms.rs"]
pub mod CollectorCoversRegistrationForms;

#[path = "Commands/CollectorCoversReferencedCommandSet.rs"]
pub mod CollectorCoversReferencedCommandSet;

#[path = "Commands/CosmeticPoisonLeavesCommandsUnchanged.rs"]
pub mod CosmeticPoisonLeavesCommandsUnchanged;
