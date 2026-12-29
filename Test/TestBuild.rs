//! # Test::TestBuild: build-time import, compilation, provenance and gating of upstream tests
//!
//! ## Contract
//!
//! - `ProgramDeclaration`: the Rest/Mountain/Cocoon element-local
//!   `Configuration/Test/Program.json` declarations agree with
//!   `Test::Build::Program` constants, stay default-off, and every consuming
//!   program names the Rest-built manifest/artifact/runtime schemas.
//! - `PlanSortsAndHashes`: `Test::Build::Plan::Fn` discovers the synthetic
//!   upstream root in sorted order, classifies tests/helpers/carried
//!   fixtures/JavaScript tests, excludes `*.integrationTest.*` and
//!   `node_modules`, hashes source bytes, de-duplicates overlapping roots and
//!   refuses a missing root; `Plan::Digest` is stable per config digest.
//! - `ConfigForcesSourceMaps`: `Test::Build::Config::Fn` keeps the product
//!   dialect but forces source maps on and minify/mangle off; `Fingerprint`
//!   changes with emitted-bytes options; `Jobs::Fn_From` is bounded by the
//!   memory-aware Hosted compiler worker budget and CPU parallelism.
//! - `CompileArtifactAndCertificate`: `Test::Build::Run::Fn_With` on a
//!   synthetic upstream tree emits `.js` + `.map` (type-stripped, CSS/static-
//!   block rewritten, no product payload), leaves product modules untouched,
//!   writes manifest schema 2 with per-module `provenance` and the additive
//!   `build` block, writes the content-addressed `test-build.json` and a
//!   canonical `Land.Certificate/1` that passes `Verify` and generator-aware
//!   freshness (`Artifact::Verify_Freshness`), and `Test::Build::Check::Fn`
//!   verifies it read-only.
//! - `FreshnessVerifiesInputRoots`: `Artifact::Verify_Freshness` re-hashes
//!   module/fixture input rows from the upstream source root, harness input
//!   rows from the harness source directory and the `config/*` sections against
//!   the recorded config/defines digests; a source edit, a harness asset edit
//!   or a wrong config digest after assembly is a `StaleInput`, and restoring
//!   the bytes makes the certificate fresh again.
//! - `DeterministicAndCacheHit`: identical inputs produce byte-identical
//!   artifact/certificate bytes across passes and fresh targets; the second
//!   pass is a content-addressed compile-cache hit; a source edit changes the
//!   plan/artifact/certificate and only unchanged modules hit the cache.
//! - `CacheNegativeControls`: the compile-cache key changes with the
//!   configuration digest, module path and source bytes; cold, stale,
//!   truncated, wrongly typed, poisoned-digest and foreign-slot records are
//!   misses that never write the destination; a stale temp sibling is ignored,
//!   collection sweeps it, and eviction misses until `Store` records again.
//! - `CheckDetectsDrift`: drifted outputs, missing maps, tampered artifact
//!   digests and tampered manifest provenance are reported; a missing
//!   certificate is an error.
//! - `GatingIsDefaultOff`: the runtime gate parser, the `TestStage` feature
//!   gating of `Test` and its `Server::Run::Fn` call site, the default-off
//!   `TestBuild` target, Maintain's `TestStage` axis and the absence of
//!   `Script/Test`/`LandTestMode` in package lifecycle hooks hold.
//! - `ExtensionStage`: `Test::Build::Run::Fn_With` on a synthetic tree with
//!   extension sources compiles the extension tests to CommonJS (Rolldown
//!   preserved modules), keeps product sibling imports external, stages the
//!   `vscode-api-tests` tree and the upstream CommonJS runner closure, records
//!   manifest/artifact/certificate rows and provenance, is deterministic and
//!   cache-reusing, and detects staged-output tampering read-only; a template
//!   literal containing `import`/`export` text is valid CommonJS while real
//!   static ESM declarations are still flagged.
//! - `ExtensionInventory`: read-only inventory of the pinned upstream
//!   extension-host suites (8 suites, 119 `.test.ts`, 135 compiled `.ts`
//!   modules, 1,156 static test definitions, 162 static suite definitions,
//!   CommonJS `test/package.json` and runner closure); when the Rest target
//!   carries the staged extension outputs, every one of the 119 runnable
//!   `*.test.js` outputs and its helpers must parse without static ESM syntax.
//! - `MUST` run only with the `TestStage` feature: the target declares
//!   `required-features = ["TestStage"]` in `Element/Rest/Cargo.toml`, so a
//!   default `cargo test -p Rest` never compiles this target or the `Test`
//!   module.
//!
//! ## Limits
//!
//! - Uses synthetic upstream trees under `tempfile`; the real full-corpus
//!   compile remains the ignored manual gate in `Test/Stage/Tests/Tests.rs`
//!   (`Full_Corpus_Compiles_When_Upstream_Is_Present`).
//! - These are authored gates: they were not executed while builds were paused
//!   and must be run after the `TestStage` Rest/Maintain rebuild (see the
//!   build-matrix inspection report for exact commands).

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

#[path = "TestBuild/Support.rs"]
pub mod Support;

#[path = "TestBuild/ProgramDeclaration.rs"]
pub mod ProgramDeclaration;

#[path = "TestBuild/PlanSortsAndHashes.rs"]
pub mod PlanSortsAndHashes;

#[path = "TestBuild/ConfigForcesSourceMaps.rs"]
pub mod ConfigForcesSourceMaps;

#[path = "TestBuild/CompileArtifactAndCertificate.rs"]
pub mod CompileArtifactAndCertificate;

#[path = "TestBuild/FreshnessVerifiesInputRoots.rs"]
pub mod FreshnessVerifiesInputRoots;

#[path = "TestBuild/DeterministicAndCacheHit.rs"]
pub mod DeterministicAndCacheHit;

#[path = "TestBuild/CacheNegativeControls.rs"]
pub mod CacheNegativeControls;

#[path = "TestBuild/CheckDetectsDrift.rs"]
pub mod CheckDetectsDrift;

#[path = "TestBuild/GatingIsDefaultOff.rs"]
pub mod GatingIsDefaultOff;

#[path = "TestBuild/ExtensionStage.rs"]
pub mod ExtensionStage;

#[path = "TestBuild/ExtensionInventory.rs"]
pub mod ExtensionInventory;
