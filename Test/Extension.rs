//! # Test::Extension: the derived catalogue and the package manifest agree
//!
//! ## Contract
//!
//! - Suite over `Extension::Catalog::Fn(&Layout::Default::Fn())`: more than
//!   fifty rows are derived, and every non-excluded row with a `Main` entry and
//!   a non-`dist/` root resolves to an existing source directory.
//! - `Extension::Compile` compiles a declared `browser` entry from `src/` into
//!   `out/`.
//! - `Enablement_Rewrite_Is_Idempotent`: the storage program set injects both
//!   `extensions:setDisabled` bridges and all four overlay reads, and a second
//!   run reports `AlreadyPresent`.
//! - `Manifest_Declares_Every_Extension_Dependency`: every dependency name
//!   derived by `Catalog::Dependency_Names` appears in Rest's `package.json`
//!   `dependencies`.
//! - `Extension::Builtin::Extract` streams large entries through the shared
//!   atomic writer and a failed extraction leaves no temporary file or escaped
//!   entry and removes its staging directory (mechanism: `assert`).
//! - Refuses a missing source root or an undeclared package by failing the
//!   assertion with the offending names (mechanism: `assert`).
//!
//! ## Limits
//!
//! - Depends on the pinned Editor tree and `package.json`; an upstream
//!   extension or dependency change fails until the manifest is updated.
//! - Skips `dist/` bundles and excluded directories; does not compile an
//!   extension.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[path = "Extension/EveryMainEntryHasASourceRoot.rs"]
pub mod EveryMainEntryHasASourceRoot;
#[path = "Extension/EnablementRewriteIsIdempotent.rs"]
pub mod EnablementRewriteIsIdempotent;
#[path = "Extension/BrowserEntryCompilesFromSrc.rs"]
pub mod BrowserEntryCompilesFromSrc;
#[path = "Extension/CompilesCommonJsAndRepairsStaleEsm.rs"]
pub mod CompilesCommonJsAndRepairsStaleEsm;
#[path = "Extension/ManifestDeclaresEveryExtensionDependency.rs"]
pub mod ManifestDeclaresEveryExtensionDependency;
#[path = "Extension/RestoredUpstreamOriginalsStayShipped.rs"]
pub mod RestoredUpstreamOriginalsStayShipped;
#[path = "Extension/BlockedUpstreamOriginalsStayExcluded.rs"]
pub mod BlockedUpstreamOriginalsStayExcluded;
#[path = "Extension/WebviewBundleResolvesRelativeStagingRoot.rs"]
pub mod WebviewBundleResolvesRelativeStagingRoot;
#[path = "Extension/BuiltinExtensionPinsComeFromProductJson.rs"]
pub mod BuiltinExtensionPinsComeFromProductJson;
#[path = "Extension/BuiltinExtensionStagesFromVerifiedCache.rs"]
pub mod BuiltinExtensionStagesFromVerifiedCache;
#[path = "Extension/BuiltinExtensionRejectsUnverifiedArchive.rs"]
pub mod BuiltinExtensionRejectsUnverifiedArchive;
#[path = "Extension/BuiltinExtensionExtractStreamsLargeEntry.rs"]
pub mod BuiltinExtensionExtractStreamsLargeEntry;
#[path = "Extension/BuiltinExtensionExtractCleansFailedEntries.rs"]
pub mod BuiltinExtensionExtractCleansFailedEntries;
#[path = "Extension/BuiltinExtensionFetchesFromConfiguredGallery.rs"]
pub mod BuiltinExtensionFetchesFromConfiguredGallery;
#[path = "Extension/WebviewBuildsUpstreamMermaidAndPDFOutputs.rs"]
pub mod WebviewBuildsUpstreamMermaidAndPDFOutputs;
#[path = "Extension/WebviewBundlesMarkdownPreviewWithoutMissingDevelopmentDependency.rs"]
pub mod WebviewBundlesMarkdownPreviewWithoutMissingDevelopmentDependency;
