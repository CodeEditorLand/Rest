//! # Test::Build: build-time import and compilation of the Microsoft/VS Code upstream tests
//!
//! ## Contract
//!
//! - Declares the first-class test-build program of Rest (only compiled with
//!   the off-by-default `TestStage` Cargo feature because `Test` is
//!   feature-gated): `Program` (element-local declaration and identity), `Plan`
//!   (deterministic discovery + source hashing), `Config` (test compile policy
//!   derived from the product config), `Jobs` (bounded worker count), `Cache`
//!   (content-addressed compile cache), `Compile` (bounded parallel OXC compile
//!   + fixture carry), `Artifact` (content-addressed `test-build.json`
//!   + canonical `Land.Certificate/1`), `Check` (read-only verification),
//!   `Run` (the stage orchestrator) and `Summary` (typed outcome).
//! - The upstream tests are imported at build time: their TypeScript is read
//!   from the pinned Editor checkout, type-stripped/transformed/emitted by
//!   Rest's OXC pipeline (the product compiler configuration, with source maps
//!   forced on and minify/mangle off), and written as JavaScript `.js`/`.mjs`/
//!   `.cjs` modules plus `.map` siblings into `<Target>/out/vs/...`. Fixtures
//!   and JavaScript tests are carried verbatim; test helpers compile beside the
//!   tests; the harness, curated `src/` fixtures and test-only packages are
//!   staged as the test-runtime companion. No runtime TypeScript inference or
//!   transpilation is needed: the manifest and artifact only ever list
//!   JavaScript outputs.
//! - `Extension`: the upstream extension-host suites (the eight
//!   `scripts/test-web-integration` invocations) are compiled from the pinned
//!   `extensions/*/src` test roots into the extension `out/` directories as
//!   CommonJS, with the `vscode-api-tests` extension tree, the upstream
//!   `test/integration/electron/testrunner` closure and the `test-runtime`
//!   test-only packages staged as their runtime companion. Their modules,
//!   fixtures and runner files are listed in the additive `extensions` block of
//!   `manifest.json` (schema 2) and in `test-build.json`/the certificate.
//! - The product tree is never touched by default: `Server::Run::Fn` calls the
//!   stage only when both the `TestStage` feature and `LandTestMode` are on,
//!   after every product phase, and the stage writes only into the staging root
//!   that is then swapped atomically.
//! - Ownership: Rest owns this build program (`Test/Build/**`,
//!   `Test/Stage/{Compile,Rewrite,Manifest,Run}.rs`,
//!   `Configuration/Test/Program.json`); Mountain and Cocoon own their
//!   execution programs in their own `Configuration/Test/Program.json` and
//!   consume `out/vs/land-test/manifest.json` (schema 2),
//!   `out/vs/land-test/test-build.json` (schema 1) and `test-runtime.json`
//!   (schema 1).
//!
//! ## Limits
//!
//! - Compiles and stages only; it never executes a test. Execution belongs to
//!   the Mountain/Cocoon test programs and the `Script/Test` lanes.
//! - `*.integrationTest.*` files and the integration/smoke suites remain a
//!   later, separate suite; this program imports the unit corpus plus the eight
//!   extension-host suites under `Extension`.
//! - A clean staging run rebuilds from source; the compile cache is advisory
//!   and lives inside the disposable tree.

pub mod Artifact;

pub mod Cache;

pub mod Check;

pub mod Compile;

pub mod Config;

pub mod Extension;

pub mod Jobs;

pub mod Plan;

pub mod Program;

pub mod Run;

pub mod Summary;
