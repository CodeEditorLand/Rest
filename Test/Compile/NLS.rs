//! # Test::Compile::NLS: NLS tests: extraction, localize replacement, source order and metadata documents

#[path = "NLS/NLSExtractReadsObjectKeyForm.rs"]
pub mod NLSExtractReadsObjectKeyForm;

#[path = "NLS/NLSExtractRefusesNonStringLiterals.rs"]
pub mod NLSExtractRefusesNonStringLiterals;

#[path = "NLS/NLSLocalize2ReplacementKeepsValueAndOriginal.rs"]
pub mod NLSLocalize2ReplacementKeepsValueAndOriginal;

#[path = "NLS/NLSMessagesAndTreeKeepSourceOrder.rs"]
pub mod NLSMessagesAndTreeKeepSourceOrder;

#[path = "NLS/NLSModulesAndMetadataDocuments.rs"]
pub mod NLSModulesAndMetadataDocuments;

#[path = "NLS/NLSReplacesObjectKeysAndFormatsTrailingArguments.rs"]
pub mod NLSReplacesObjectKeysAndFormatsTrailingArguments;

#[path = "NLS/NLSRoundTrip.rs"]
pub mod NLSRoundTrip;
