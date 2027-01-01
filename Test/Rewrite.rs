//! # Test::Rewrite: the loader base URL is selected by its shape
//!
//! ## Contract
//!
//! - `BaseURLIsRewritten`: `Rewrite::Resource::Loader::Fn(<Source>, <Module>)`
//!   returns `Rewritten` text that starts with
//!   `Resource::Loader::Marker::Const`, contains `new URL(location.origin +
//!   "/Static/Application/")` and no longer mentions `vscode-file`.
//! - `SecondRunIsAlreadyPresent`: re-running `Resource::Loader::Fn` on
//!   rewritten output returns `AlreadyPresent`.
//! - Refuses a construction whose last template chunk does not end in `/out/`
//!   and a missing construction as `Absent`, and a parse error as `Err`
//!   (mechanism: `Contract::Outcome::ContractOutcomeEnumType`/`Result`
//!   assertions).
//! - `WorkerEntryBecomesAnAbsoluteURL`, `NonWorkerURLIsAbsent` and
//!   `SecondWorkerRunIsAlreadyPresent`: `Rewrite::Resource::Worker::Fn(<Text>,
//!   <Module>)` rewrites a worker entry to `/Static/Application/<resolved>`,
//!   leaves a non-worker URL alone and is idempotent;
//!   `WorkerEntryInStagingTreeGetsTreeRelativeURL` and
//!   `StaticTemplateWorkerEntryBecomesAnAbsoluteURL` cover the staging root
//!   strip and a static template literal;
//!   `BrowserURIWorkerDescriptorBecomesAnAbsoluteURL`,
//!   `BrowserURIBoundIframePathBecomesAnAbsoluteURL`,
//!   `BrowserURINonWorkerPathIsAbsent` and
//!   `LowerCaseWorkerMainEntryBecomesAnAbsoluteURL` cover the
//!   `FileAccess.asBrowserUri` worker/iframe descriptor form, its file-local
//!   string constant, non-worker refusal and lowercase `workerMain` entries.
//! - `StylesheetChainFollowsTheJoin`, `IconThemeChainFollowsItsJoin` and
//!   `UnrelatedModuleIsAbsent`: `Rewrite::Resource::Icon::Fn` appends the
//!   marker and chain to the `iconsStyleSheet.js` and `fileIconThemeData.js`
//!   joins, and returns `Absent` for an unowned module.
//! - `ChainFollowsThePlacement` and `BaseURLFollowsThePlacement`:
//!   `Resource::Icon::ChainFor::Fn` and `Resource::Loader::ReplacementFor::Fn`
//!   follow the supplied `Contract::Placement::ContractPlacementRow`, and
//!   `Contract::Witness::Fn()` equals `Resource::Icon::Chain::Fn()`.
//! - `OutputFolderRejectionIsCaught` and its siblings:
//!   `Rewrite::Resource::OutputFolder::Fn` appends `.catch(() => undefined)`
//!   with the marker, returns `AlreadyPresent` on a second run and `Absent` for
//!   another `.then` anchor.
//! - `SecretStorageProviderIsRewritten` and its siblings:
//!   `Rewrite::Resource::SecretStorage::Fn` replaces the browser workbench
//!   `secretStorageProvider` option with the route-installed native provider
//!   global, returns `AlreadyPresent` on a second run and `Absent` when the
//!   option is absent.
//! - `TextAreaFocusReconcilesStaleDomFocus` and its siblings:
//!   `Rewrite::Resource::TextAreaFocus::Fn` makes the textarea input's
//!   `isFocused` reconcile `_hasFocus` with the DOM, stamps its marker, returns
//!   `AlreadyPresent` on a second run and `Absent` for text without the exact
//!   emitted method.
//! - `CheckpointMarksWrapEveryAnchorOnce`, `BootMarksAndBackfillAreInserted`
//!   and `EnablementProgramLandsInBothMethods`: `Rewrite::Shapes::Program::Fn`
//!   places each program set, returns `AlreadyPresent` on a second run, and
//!   reports `Absent(<shape>)` or `Ambiguous(<shape>, <Count>)` for a missing
//!   or repeated anchor.
//! - `HostInvokeResolvesThroughTheBridgeHost`: the boot invoke placeholder
//!   resolves to `globalThis.__LAND_HOST__?.Invoke` and never hardcodes a Tauri
//!   global.
//! - `BootMainRendersAnchorAndHostInvoke`: `Boot/Main` renders the actual
//!   `await result.main(configuration)` anchor and the resolved host invoke
//!   with no placeholders left, including for a top-level `await` fragment.
//! - `DragProgramStampsTitlebarOnce` and `DragSetOwnsBothTitlebarParts`:
//!   `Rewrite::Shapes::Program::Configure::Drag::Fn` prepends the Tauri
//!   drag-region stamp to a titlebar module, returns `AlreadyPresent` on a
//!   second run, and `Rewrite::Shapes::Program::Apply::Apply::Fn` owns both
//!   titlebar-part module suffixes and no other module.
//! - `MUST` compare the whole rewritten URL expression, not a shape (mechanism:
//!   exact `contains`/`starts_with` assertions).
//!
//! ## Limits
//!
//! - Tests only the fixture shapes in this file; other upstream modules and
//!   other `Rewrite` paths are not exercised.
//! - The icon and output-folder rewrites match exact emitted text, so the suite
//!   proves the anchor text, not a general parser.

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

#[path = "Rewrite/Support.rs"]
pub mod Support;
#[path = "Rewrite/Resource.rs"]
pub mod Resource;
#[path = "Rewrite/Program.rs"]
pub mod Program;
