<table>
	<tr>
		<td>
			<a href="https://GitHub.Com/CodeEditorLand/Rest" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Rest?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Rest?label=Update&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/last-commit/CodeEditorLand/Rest?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Update" title="Update" />
				</picture>
			</a>
			<br />
			<a href="https://GitHub.Com/CodeEditorLand/Rest" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Rest?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Rest?label=Issue&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/issues/CodeEditorLand/Rest?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Issue" title="Issue" />
				</picture>
			</a>
		</td>
		<td>
			<a href="https://github.com/CodeEditorLand/Rest" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Rest?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Rest?style=flat&label=Star&logo=github&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/stars/CodeEditorLand/Rest?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Star" title="Star" />
				</picture>
			</a>
			<br />
			<a href="https://GitHub.Com/CodeEditorLand/Rest" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Rest/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Rest/total?label=Download&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/downloads/CodeEditorLand/Rest/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Download" title="Download" />
				</picture>
			</a>
		</td>
	</tr>
</table>

# [**Rest**][Rest] ⛱️

**Plane / Owner** - Product plane, owner [`Rest`][Rest] ⛱️: the `OXC`
`TypeScript` compiler and output-transform Element. It owns the compiled
`VS Code` tree (`Target/Microsoft/VSCode`), the `FileProtocol` rewrite
(`extensions:get` / `file:read`), and the `land.rest.bundle.request.v1` →
`land.rest.bundle.v1` bundle protocol. The product-plane boundary gate
(`Configuration/Source/Boundary/`) refuses references to `Research/` artifacts,
`Research/Keys` and driver crates.

The `OXC` `TypeScript` Compiler and Output-Transform Element for
[`Land`][Land] 🏞️ ⛱️

> **`VS Code` ships a `TypeScript` source tree and expects a build toolchain to
> turn it into the modules the editor runs. Without one native pipeline, every
> consumer would reinvent parsing, transformation, module resolution,
> localization, stylesheet compilation and provider placement - and each
> reinvention would drift from the tree the others load. [`Rest`][Rest] ⛱️ is
> that pipeline: one compiler on `OXC`, one typed option surface, one staged
> product tree.**

_"One parse per file, one process per build, and no `Node.js` process in the hot
path."_

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](https://github.com/CodeEditorLand/Rest/tree/Current/LICENSE)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Rust Version](https://img.shields.io/badge/Rust-1.85+-orange.svg)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/Edition-2024-blue.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![NPM Version](https://img.shields.io/npm/v/@codeeditorland/rest.svg)](https://www.npmjs.com/package/@codeeditorland/rest)
[![Node.js](https://img.shields.io/badge/Node.js-24+-339933.svg)](https://nodejs.org/)

**[`Rust` API Documentation](https://rust.documentation.rest.editor.land/)** 📖

**[`@codeeditorland/rest`](https://www.npmjs.com/package/@codeeditorland/rest)**
📦

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Key Features](#key-features)
3. [Core Architecture Principles](#core-architecture-principles)
4. [System Architecture](#system-architecture)
5. [Key Components](#key-components)
6. [Project Structure](#project-structure)
7. [In the Land Project](#in-the-land-project)
8. [Getting Started](#getting-started)
9. [Security](#security)
10. [Compatibility](#compatibility)
11. [API Reference](#api-reference)
12. [Related Documentation](#related-documentation)
13. [License](#license)
14. [Changelog](#changelog)
15. [Funding & Acknowledgements](#funding--acknowledgements)

---

## Overview 📋

[**Rest**][Rest] ⛱️ is the `TypeScript`/`JavaScript` compiler and
output-transform Element of the [**Land**][Land] 🏞️ Code Editor. It owns the
compiled `VS Code` tree in `Target/Microsoft/VSCode` (`out/`, `extensions/`,
`node_modules/`): it compiles the pinned `VS Code` source tree
(`Dependency/Microsoft/Dependency/Editor`) into the modules
[**Cocoon**][Cocoon] 🦋 (which hosts the vanilla extension host) and
[**Sky**][Sky] 🌌 load at run time - parsing, transforming and generating with
**OXC** `0.163.0` in one `Rust` process, with no `Node.js` process in the hot
path. The same crate compiles the `VS Code` tree for the browser and remote
workbench variants, places the provider modules, rewrites, stylesheets and
generated artefacts the tree runs with, and bundles the workbench for
[**Sky**][Sky] 🌌.

[Rest][Rest] ⛱️ is what brings the `VS Code` workbench to Land. The compiled
tree carries the editor UI, the workbench services and the extension host. That
is what lets Land run `VS Code` extensions, language features, themes and
keybindings.

The same crate derives the facts and models the other Elements read as data. It
also owns the `FileProtocol` rewrite that routes `vscode-file://`,
`vscode-userdata://`, `vscode-resource://` and `vscode-remote://` reads and
writes through [**Mountain**][Mountain] ⛰️'s `file:read` / `file:write` and
`extensions:get`.

The crate is a bounded set of modules rather than one pipeline function:

- **`Compiler`** - one file from source text to `JavaScript`: parse, semantic,
  transform and generate under one allocator, so the AST never outlives the
  arena it was parsed into.
- **`Configuration`** - the typed options every pass reads, one shape per
  question (`Configuration/Source/Configuration/Request/` and
  `Configuration/Source/Configuration/Stage/`).
- **`Server`** - the staged tree build and its ordered phases (`Staging`,
  `File`, `Dependency`, `Carry`, `Stylesheet`, `Generated`, `Map`), plus
  `Product`, `Polyfill` and `Tree`.
- **`Bundle`, `Bundler`, `Rewrite`, `Substitute`, `Apply`, `Artifact`,
  `Extension`, `Style`, `NLS`, [`Worker`][Worker] 🍩, `Schema`, `Policy`,
  `Boundary`, `Layout`, `Flavor`, `Classify`, `Reach`, `Plan`, `Receipt`,
  `Model`, `Fact`** - the surface operations that make upstream's modules
  resolve and run under [`Land`][Land] 🏞️, the workbench bundle protocol, and
  the derived data.
- **`CLI`** - one clap surface, one dispatcher, and the walk the default path
  runs.

**[Rest][Rest] ⛱️ is engineered to:**

1. **Compile at Native Speed** - Expose the `OXC` pipeline as a `Rust` library
   and CLI: one parse per file, `rayon` across cores, no `Node.js` fallback.
2. **Own the Compiled Tree** - Compile the `VS Code` tree into
   `Target/Microsoft/VSCode`, swap it in atomically, and carry the extensions,
   product metadata, stylesheets and generated artefacts beside `out/` for
   [Cocoon][Cocoon] 🦋's vanilla extension host and [Sky][Sky] 🌌's workbench.
3. **Keep Options Typed** - Every configuration and CLI-argument type lives in
   `Configuration/Source/Configuration/` and `Configuration/Source/CLI/`, so
   malformed input is rejected before it reaches build logic.
4. **Place What the Tree Runs With** - Substitute provider modules, rewrite
   upstream URLs, wrap workers, extract and replace NLS strings, and copy or
   inline artefacts by declared contract.
5. **Bundle for [Sky][Sky] 🌌** - Validate a `land.rest.bundle.request.v1`
   request, bundle the selected workbench entry with Rolldown, and publish a
   `land.rest.bundle.v1` manifest beside the bundle files.
6. **Derive Facts and Projections** - Read the pinned source once with `OXC` and
   write the fact tables and `Model/*.md` projections other Elements consume as
   data.

---

## Key Features ⛱️

- **OXC Compiler.**

    `Configuration/Source/Compiler/` takes a file's text to its output path
    through parse (`Configuration/Source/Compiler/Stage/Parse.rs`), semantic,
    transform (`Configuration/Source/Compiler/Stage/Transform.rs`) and generate
    (`Configuration/Source/Compiler/Stage/Generate.rs`) in one allocator scope,
    so the AST never outlives the arena it was parsed into. `OXC` is `0.163.0`.
    A parse, transform or codegen failure becomes an error naming the stage.
    `Compiler::Lifecycle::Run` walks entries, reports each diagnostic and fails
    the run; `Compiler::Lifecycle::Watch` rebuilds the changed file. `--Minify`,
    `--Mangle`, `--StripComments` and `--Generated` are first-class flags.

- **Typed Configuration.**

    `Configuration/Source/Configuration/` declares one option shape per
    question: `Request` (`Compile`, `Compiler`, `Effective`, `Profile`) and
    `Stage` (`Bundle`, `Generate`, `NLS`, `Parse`, `Transform`, `Worker`), plus
    `ModuleFormat`. `Configuration/Source/CLI/Run/Options.rs` derives `Compile`
    and `Watch` options from the defaults in one place, so an option cannot be
    defaulted in one pass and patched in another. Boolean gates are true only
    when the environment variable is the literal `true`
    (`Configuration/Source/Flag.rs`).

- **Compile and Watch.**

    `Rest Compile` builds a selected root with `--Input`, `--Output`,
    `--Target`, `--Module`, `--SourceMaps`, `--UseDefineForClassFields`,
    `--Parallel`, `--Exclude`, `--Minify`, `--Mangle`, `--StripComments`,
    `--Generated`, `--Define` and `--DefineFile`. `Rest Watch` recompiles one
    changed file on every write using the same options value; it carries no
    `--Parallel` or `--Exclude`, because a watched rebuild rebuilds the file
    that changed. `--Live` watches the whole Land workspace, re-runs the
    affected tasks, recompiles [Sky][Sky] 🌌 and reloads the page; `--Port` sets
    the live-reload endpoint and `--Variant` selects the [Sky][Sky] 🌌 shell
    variant. The live watch `Pipeline` runs `Substitute::Install` as part of its
    rewrite pass.

- **Server Build.**

    `Rest Server` compiles the pinned `VS Code` source tree and swaps the staged
    tree into `Target/Microsoft/VSCode`. `Staging::Recover` restores an
    interrupted swap, then the staging root is cleared and (with `Clean` off)
    the previous tree is copied in. The phases are Staging, Compile, Declare,
    Packages, Carry, Polyfill, Product, Rewrites, Generated, Artifact,
    Extensions and Swap; every phase writes to the staging root and
    `Staging::Swap` replaces the live tree only after every phase succeeds. The
    rewritten output includes `ExtHostShim.Written` alongside the builtin,
    search, telemetry and asset rewrite outputs. `Product` selects the flavour.
    The `vsda` package is omitted from the placed runtime dependencies: the
    workspace copy is a stub with no `validator`/`signer` exports, so the server
    takes its no-vsda path (`_vsdaMod = null`) and accepts an unsigned WebSocket
    handshake; the build prints `vsda\tomitted` naming that consequence.

- **Product Flavours.**

    `Flavor::Enum` is the closed set of products [Rest][Rest] ⛱️ can build:
    `Server` (the node server, which serves the tree itself), `Static` (the
    static tree), `ExtensionHost`, `ExtensionHostWorker`, `Desktop` and `IPC`
    (the static workbench served over Tauri IPC with the node extension host).
    Aliases `Web`, `Extension`, [`Worker`][Worker] 🍩 and `Electron` map to
    their declared spellings. An unknown spelling is reported and the run ends -
    never defaulted.

- **Stylesheet Provider.**

    `Configuration/Source/Style/` is the half of the compilation surface `OXC`
    cannot cover. `lightningcss` parses, transforms and prints CSS, so
    stylesheet compilation lives beside the `JavaScript` provider rather than
    inside it (`Style::Compile`, `Style::Bundle`).
    `Configuration/Source/Server/Stylesheet/` rewrites the stylesheet payloads.

- **Localization Passes.**

    `Configuration/Source/NLS/` extracts localizable entries from source,
    replaces `localize(...)` calls with their values, bundles one language and
    writes the metadata `VS Code`'s loader reads (`Entry`, `Extract`, `Replace`,
    `Bundle`, `Generate`, `Metadata`). Extraction is lexical, so a key in a
    comment is not a key.

- **Worker Wrapping.**

    `Configuration/Source/Worker/` wraps one worker file for its context.
    `Detect` finds a worker, `Kind` names its kind, `Bootstrap` prepends the
    bootstrap that kind needs, and `Info` carries the facts a detected worker
    exposes.

- **Bundling.**

    `Rest Bundle` bundles entries with Rolldown (`--Entry`, `--Out`, `--Format`,
    `--Platform`, `--Minify`, `--SourceMaps`, `--External`, `--Define`,
    `--DefineFile`, `--Alias`, `--Banner`, `--KeepNames`).
    `Configuration/Source/Bundle/` owns the workbench bundle protocol:
    `Rest WorkbenchBundle --Request <path> --Out <dir>` validates a
    `land.rest.bundle.request.v1` request, bundles the selected workbench entry
    with Rolldown, and publishes a `land.rest.bundle.v1` manifest beside the
    bundle files. `Bundle::Mode::Enum` names the four builds: `SingleFile` (the
    default), `Bundle` (concatenate entries), `Watch` (a watch-mode request that
    runs one build; live file watching is `Rest Watch`) and `Rolldown` (an
    explicitly selected bundler, never a fallback).
    `Configuration/Source/Bundler/` wraps Rolldown and the single-file
    transpile. The manifest records the build identity, variant, entry, every
    bundle file with its byte length and SHA-256, the runtime roots
    (`vscodeFileRoot`, `workerBase`, `nls`, `product`) and the input digests;
    the bundle is written into a staging directory and published atomically with
    the manifest written last.

- **Upstream Rewrites.**

    `Configuration/Source/Rewrite/` keeps compiled upstream modules resolving
    under [`Land`][Land] 🏞️: `Resource` (`Loader` for the workbench loader's
    base URL, [`Worker`][Worker] 🍩 for worker-entry URLs, `Icon` for stylesheet
    and file-icon URL chains, `OutputFolder` for the lazy output-folder
    rejection), `Pass` (`Builtin`, `Search`, `Telemetry`, `ExtHostShim`,
    `Asset`), `Shapes`, `Webview`, `Style`, `Program`, `Macro` and `Contract`.
    `Loader` and [`Worker`][Worker] 🍩 find their constructions by AST shape;
    `Icon` and `OutputFolder` anchor on exact emitted text. Each records
    `Absent` rather than a silent miss. The `Polyfill` payloads cover
    `FileProtocol` (routes `vscode-file://` `GET` to `file:read` and
    `PUT`/`POST` to `file:write`, resolves `vscode-resource://` authorities
    through `extensions:get` then `file:read`, and serves `vscode-remote://`
    only for local authorities), `IPCRenderer`, `Process`, `Telemetry` and
    `Tauri`. `Expose` patches the workbench-creating modules.

- **Typed Substitutions.**

    `Configuration/Source/Substitute/` holds the replacement contracts as data:
    an original module, a provider module, the exports that must survive, and a
    companion copy that places the provider (`Contract`, `Select`, `Infer`,
    `Type`, `Materialize`). `Substitute::Install` places the providers the
    compiled tree runs with - the telemetry service, both workbench update
    variants, and the extension gallery - and runs in the live watch `Pipeline`.
    `Configuration/Source/Rewrite/Pass/Telemetry.rs` rewrites the upstream 1DS
    endpoint modules.

- **Artifact Placement.**

    `Configuration/Source/Artifact/` puts a provider module where the contract
    expects it. `Place` realises a declared candidate set. `Copy` copies one
    file or tree, skipping entries already matching by size and time. `Inline`
    writes a `data:text/javascript,` body. `Realise` turns a chosen candidate
    into an outcome. `Server` derives the tree's placements from `Layout`.

- **Extension Manifest Derivation.**

    `Configuration/Source/Extension/` produces one document describing every
    extension the product can see: id, directory and manifest with NLS
    placeholders resolved, read from the extension roots (`Catalog`, `Packages`,
    `Manifest`, `Compile`).

- **Source Facts.**

    `Rest Fact` derives what the pinned source declares by `OXC`: services,
    consumers, channels, commands, keybindings, state families, events,
    conditions, proxies and schemas, plus the mine tables
    (`Configuration/Source/Fact/`). One scan writes every table and the
    generated fact tree under `Generated/Fact/`; a review claim survives
    re-mining. The VS Code TypeScript schema parser
    (`Configuration/Source/Schema/`) derives the language-feature model from
    `languageFeatures.ts`, `extHost.api.impl.ts` and `vscode.d.ts`, and owns
    `API`, `Inventory`, `Protocol`, `Types`, `Unified` and the procedural
    `Fixture`. `Fact::Upstream::VSCodeSchema` runs as a side pass in `Rest Fact`
    and writes `vscode-schema.json`, `vscode-api.json`, `vscode-protocol.json`,
    `vscode-types.json` and `vscode-dts.json` under `Generated/Fact/` beside the
    existing tables without changing them. The generated fact-tree side passes
    (`facts-tree`, `routeShell`, `lifecyclePhase`, `effectClaims`, `tauriConfig`
    and `vscodeSchema`) are required: a failure fails `Rest Fact` rather than
    leaving a partial fact tree.

- **Model Projections.**

    `Rest Model` re-emits the Element's `Model/*.md` projections from the store
    (`Channels`, `Commands`, `Conditions`, `Extensions`, `Proxies`, `Receipts`,
    `Requirement`, `Schemas`, `Services`, `Workarounds`). The store is working
    state; git holds text a reviewer can diff.

- **Policy and Receipts.**

    `Configuration/Source/Policy/` classifies operations that weaken a trust
    boundary and requires a grant before one is realised (`Review`, `Permit`).
    `Configuration/Source/Receipt/` binds a subject, the payload applied and the
    resulting bytes; it answers whether the text in hand **is** that realisation
    by digest rather than by a marker comment.

- **Reach and Explore.**

    `Rest Reach` walks the compiled tree from a declared entry set and reports
    how much of it is reachable in files and bytes
    (`Configuration/Source/Reach/`). `Rest Explore` measures the source tree
    instead: contexts, typed holes, entry reach, source SCCs and the stepwise
    generative sequence (`Configuration/Source/CLI/Run/Inspect/Explore.rs`).

- **History and Provider.**

    `Rest History` replays one file's revisions over the pinned Editor's git
    history into a JSONL receipt
    (`Configuration/Source/CLI/Run/Inspect/History.rs`); the JSONL report
    (`--Out`) and its resumable cursor (`--Cursor`) are the verb's external
    contract, with the cursor validated against its exact `Blob`/`Date`/`Rev`
    schema and written atomically through `Hosted::File::WriteChanged`, and
    every receipt line validated on read. `Rest Provider` prints the
    provider-owned build defines as shell exports
    (`Configuration/Source/CLI/Run/Service/Provider.rs`).

- **Build-Time TypeScript.**

    `Configuration/Build.rs` (with `Configuration/Build/`) bakes the crate
    version and compiles the runtime sources
    (`Configuration/Source/Inline/Runtime/`) and the script `TypeScript` under
    `Configuration/Source` (except `Configuration/Source/Inline/` and
    `Configuration/Source/Rewrite/Polyfill/`) into `OUT_DIR` with the in-process
    `OXC` pipeline and includes the result. The shell polyfill bundles are
    compiled at tree-build time by `Server::Polyfill`. What the emitter uses is
    compiled code, not a hand-written string.

- **Self-Hosted NPM Package.**

    `@codeeditorland/rest` ships the compiled binary and a thin CLI wrapper.
    `Configuration/Source/prepublishOnly.sh` compiles the package's own
    `TypeScript` (`Configuration/Source/NPM/Index.ts`,
    `Configuration/Source/Bin/Rest.ts`) with [Rest][Rest] ⛱️ itself into
    `Target/NPM` and `Target/Bin`. `prepublishOnly.sh` builds the release binary
    for the detected target triple and copies it to `bin/`. The compiled
    `Target/Bin/Rest.js` resolves `REST_BINARY_PATH`, the workspace target
    builds, then `bin/Rest[.exe]` at run time; no install-time script runs.

- **Test Harnesses.**

    `Test/` holds one integration suite per concern (compile, watch, server,
    facts, substitute, rewrite, style, NLS, worker, policy, plan, receipt, reach
    and more), run with `cargo test`.

---

## Core Architecture Principles 🏗️

| Principle                         | Description                                                                                                                                                                                        | Key Components                                              |
| --------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------- |
| **OXC Is the Compiler**           | Parsing, transformation and code generation are native `OXC` calls. `Rolldown` is the explicitly selected bundler, never a fallback.                                                               | `Compiler`, `Bundle::Mode`, `Configuration`                 |
| **One Parse Per File**            | The allocator and the AST it owns are dropped together at the end of one compile block. Nothing re-parses a file to check it.                                                                      | `Compiler::Stage::Compile`, `Compiler::Stage::Parse`        |
| **Typed Options Everywhere**      | Every configuration and CLI shape lives in `Configuration/Source/Configuration/` or `Configuration/Source/CLI/`; a stage derives its options from the compiler's options in one place.             | `Configuration`, `CLI::Parser`, `Configuration::Profile`    |
| **One Layout, One Value**         | The path facts a run rests on are one `Layout::Struct` (`Dependency`, `Target`, `Source`, `Out`, `Extension`); a run cannot take the target tree from one place and `out` from another.            | `Layout`, `Layout::Default`, `Server`                       |
| **Staged Atomic Product**         | A build writes to a staging root, swaps the previous tree aside, and only then replaces it - an interrupted build leaves the previous tree untouched.                                              | `Server::Staging`, `Layout::Default`                        |
| **Refusal Over Guess**            | A rewrite construction that is absent is `Absent`; an unknown product spelling ends the run; a trust-boundary operation without a grant is refused.                                                | `Rewrite::Contract::Outcome`, `Flavor`, `Policy`            |
| **Bytes Are the Proof**           | `Apply` writes only when the bytes differ; `Receipt` answers by digest, not by a marker comment; facts are written as artefacts a consumer reads rather than greps.                                | `Apply`, `Receipt`, `Fact`                                  |
| **Deterministic Order**           | A pass declares the passes it must follow and the resources it reads and writes; `Plan` orders the set into waves instead of relying on array positions or comments.                               | `Plan`, `Model`                                             |
| **Bundle Protocol Is a Contract** | A `land.rest.bundle.request.v1` request becomes a `land.rest.bundle.v1` manifest with byte lengths, SHA-256 digests, runtime roots and input digests, published atomically with the manifest last. | `Bundle::Manifest`, `Bundle::Workbench`, `Bundle::Rolldown` |

---

## System Architecture 🏗️

```mermaid
graph LR
    classDef input    fill:#ebebeb,stroke:#888,stroke-width:1px,stroke-dasharray:5 5,color:#333;
    classDef compile  fill:#ffe0cc,stroke:#e67e22,stroke-width:2px,color:#4a1500;
    classDef surface  fill:#d0d8ff,stroke:#4a6fa5,stroke-width:1px,color:#001050;
    classDef server   fill:#d4f5d4,stroke:#27ae60,stroke-width:1px,color:#0a3a0a;
    classDef data     fill:#fff3c0,stroke:#f39c12,stroke-width:1px,color:#5a3e00;
    classDef external fill:#f0d0ff,stroke:#9b59b6,stroke-width:1px,stroke-dasharray:5 5,color:#2c0050;

    subgraph INPUT["Input"]
        Editor["Dependency/Microsoft/Dependency/Editor<br/>VS Code src/ + extensions/"]:::input
    end

    subgraph COMPILE["Compile - OXC in one Rust process"]
        CLI["CLI/Parser + CLI/Run<br/>14 PascalCase verbs"]:::compile
        Config["Configuration - typed options"]:::compile
        Compiler["Compiler - parse → semantic → transform → generate"]:::compile
        Bundler["Bundler - Rolldown"]:::compile
        CLI --> Config
        Config --> Compiler
        Config --> Bundler
    end

    subgraph SURFACE["Surface Operations"]
        Style["Style - lightningcss"]:::surface
        NLS["NLS - extract / replace / bundle"]:::surface
        Worker["Worker - detect / wrap"]:::surface
        Rewrite["Rewrite - resource / pass / polyfill"]:::surface
        Substitute["Substitute - contracts / install"]:::surface
        Artifact["Artifact - place / copy / inline"]:::surface
        Expose["Expose - workbench accessor"]:::surface
    end

    subgraph SERVER["Server - staged product"]
        Staging["Staging - build then atomic swap"]:::server
        Phases["Carry / Dependency / Stylesheet / Generated / Map"]:::server
        Product["Product - policy / substitutions"]:::server
        Staging --> Phases --> Product
    end

    subgraph BUNDLE["Bundle - Rest-Sky protocol"]
        Workbench["Bundle/Workbench<br/>request v1 → manifest v1"]:::compile
        Rolldown["Bundle/Rolldown"]:::compile
        Workbench --> Rolldown
    end

    subgraph DATA["Derived Data"]
        Fact["Fact - source facts"]:::data
        Model["Model - Model/*.md"]:::data
        Plan["Plan - effect-ordered waves"]:::data
        Receipt["Receipt - digest proof"]:::data
        Policy["Policy - trust-boundary grants"]:::data
        Reach["Reach / Explore - tree measurement"]:::data
        Plan --> Model
        Fact --> Model
    end

    subgraph OUTPUT["Product"]
        Target["Target/Microsoft/VSCode<br/>out/ + extensions/ + node_modules/"]:::server
        Manifest["land.rest.bundle.v1<br/>manifest.json"]:::compile
        Store["Model/*.md + Generated/Fact<br/>facts + projections"]:::data
    end

    subgraph CONSUMERS["Consumers"]
        Cocoon["Cocoon - extension host"]:::external
        Sky["Sky - workbench UI"]:::external
        Mountain["Mountain - server + desktop shell"]:::external
        Maintain["Maintain - build orchestration"]:::external
    end

    Editor --> CLI
    Compiler --> SURFACE
    SURFACE --> SERVER
    SURFACE --> DATA
    SERVER --> Target
    Workbench --> Manifest
    DATA --> Store
    Target --> Cocoon
    Target --> Sky
    Target --> Mountain
    Manifest --> Sky
    Maintain --> CLI
    CLI --> Store
```

**Connection paths:**

| Path                                          | Protocol / Mechanism                                         | Use Case                                                                          |
| --------------------------------------------- | ------------------------------------------------------------ | --------------------------------------------------------------------------------- |
| [`Maintain`][Maintain] 💪🏻 → [`Rest`][Rest] ⛱️ | CLI invocation                                               | Build orchestration: `Rest Compile`, `Rest Server`, `Rest WorkbenchBundle`        |
| [`Editor`][Editor] 💻 📄 → [`Rest`][Rest] ⛱️  | File-system read                                             | Source input - VS Code `TypeScript`/`JavaScript` tree and extensions              |
| [`Rest`][Rest] ⛱️ → `Target/Microsoft/VSCode` | File-system write                                            | The compiled tree [`Cocoon`][Cocoon] 🦋 loads and [`Sky`][Sky] 🌌 mounts          |
| [`Rest`][Rest] ⛱️ → [`Sky`][Sky] 🌌           | `@codeeditorland/rest` + `land.rest.bundle.v1`               | [Sky][Sky] loads the compiled tree and the bundle manifest                        |
| [`Rest`][Rest] ⛱️ → [`Mountain`][Mountain] ⛰️ | Runtime RPCs (`file:read` / `file:write` / `extensions:get`) | The rewritten `FileProtocol` resolves VS Code scheme reads and writes             |
| [`Rest`][Rest] ⛱️ → `Store` 🗃️                | Knowledge store (`LAND_STORE`) + `Model/*.md`                | Fact tables, projections and receipts                                             |
| [`Rest`][Rest] ⛱️ → `OXC`                     | Direct call                                                  | `TypeScript`/`JavaScript` parsing, transformation and code generation (`0.163.0`) |
| [`Rest`][Rest] ⛱️ → `Rolldown`                | In-process library                                           | `Bundle::Mode::Rolldown`, `Rest Bundle` and `WorkbenchBundle`                     |
| [`Rest`][Rest] ⛱️ → `lightningcss`            | Direct call                                                  | Stylesheet parse, transform and print                                             |

---

## Key Components 🧩

| Component          | Path                                       | Description                                                                                                                                                                                        |
| ------------------ | ------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Library Entry      | `Configuration/Source/Library.rs`          | Library root (`LibraryRest`) and the module tree; declares the bounded contexts as module paths.                                                                                                   |
| Binary Entry       | `Configuration/Source/Main.rs`             | Binary entry point; registers reducers, initializes OTLP telemetry, parses and dispatches the CLI.                                                                                                 |
| CLI Surface        | `Configuration/Source/CLI/Parser/Verb.rs`  | The one clap surface: `Walk`, `Compile`, `Watch`, `Land`, `Reach`, `Explore`, `Model`, `Fact`, `History`, `Server`, `Artifact`, `Provider`, `Bundle`, `WorkbenchBundle`.                           |
| CLI Dispatch       | `Configuration/Source/CLI/Run/Fn.rs`       | The one branch over the verbs; each verb is its own module (`Compile`, `Watch`, `Server`, `Artifact`, `Fact`, `Model`, ...).                                                                       |
| CLI Options        | `Configuration/Source/CLI/Run/Options.rs`  | Shared compiler flags turned into owned values once.                                                                                                                                               |
| CLI Walk           | `Configuration/Source/CLI/Path/`           | Default walk, sequential/parallel fan-out, summary; the fan-out uses the memory-aware Hosted worker budget with the `REST_WORKERS` override (`Configuration/Source/CLI/Path/Parallel/Workers.rs`). |
| OXC Compiler       | `Configuration/Source/Compiler/`           | Parse, semantic, transform and generate under one allocator; options, lifecycle and output.                                                                                                        |
| Compiler Stages    | `Configuration/Source/Compiler/Stage/`     | `Parse`, `Transform`, `Generate`, `Compile` and `Format`.                                                                                                                                          |
| Compiler Lifecycle | `Configuration/Source/Compiler/Lifecycle/` | `Run` (walk entries, diagnostics, summary) and `Watch` (rebuild a changed file).                                                                                                                   |
| Configuration      | `Configuration/Source/Configuration/`      | Typed option shapes: `Request` (`Compile`, `Compiler`, `Effective`, `Profile`) and `Stage` (`Bundle`, `Generate`, `NLS`, `Parse`, `Transform`, `Worker`), plus `ModuleFormat`.                     |
| Bundle             | `Configuration/Source/Bundle/`             | Workbench bundle protocol: `Builder`, `Entry`, `Manifest`, `Mode`, `Outcome`, `Rolldown`, `Workbench`.                                                                                             |
| Bundler            | `Configuration/Source/Bundler/`            | Rolldown wrapper and single-file transpile.                                                                                                                                                        |
| Server             | `Configuration/Source/Server/`             | Staged tree build: `Staging`, `File`, `Dependency`, `Carry`, `Stylesheet`, `Generated`, `Map`, `Product`, `Polyfill`, `Tree`.                                                                      |
| Style              | `Configuration/Source/Style/`              | CSS compilation and bundling through `lightningcss` (`Compile`, `Bundle`).                                                                                                                         |
| NLS                | `Configuration/Source/NLS/`                | Localization extraction, replacement and bundling (`Entry`, `Extract`, `Replace`, `Bundle`, `Generate`, `Metadata`).                                                                               |
| Worker             | `Configuration/Source/Worker/`             | Worker detection, kind, bootstrap and facts (`Detect`, `Kind`, `Bootstrap`, `Info`).                                                                                                               |
| Rewrite            | `Configuration/Source/Rewrite/`            | Tree rewrites, runtime payloads and polyfills (`Resource`, `Pass`, `Polyfill`, `Shapes`, `Webview`, `Program`, ...).                                                                               |
| Substitute         | `Configuration/Source/Substitute/`         | Provider substitution contracts and installation (`Contract`, `Install`, `Select`, `Infer`, `Type`, `Materialize`).                                                                                |
| Apply              | `Configuration/Source/Apply/`              | Applies contracts, defines and fold rules to a tree.                                                                                                                                               |
| Artifact           | `Configuration/Source/Artifact/`           | Placement: `Place`, `Copy`, `Inline`, `Realise`, `Server`.                                                                                                                                         |
| Extension          | `Configuration/Source/Extension/`          | Built-in extension manifest derivation and compilation (`Catalog`, `Packages`, `Manifest`, `Compile`).                                                                                             |
| Classify           | `Configuration/Source/Classify/`           | Extension, source type and module-format classification.                                                                                                                                           |
| Schema             | `Configuration/Source/Schema/`             | VS Code TypeScript schema extraction (`API`, `Inventory`, `Protocol`, `Types`, `Unified`, `Fixture`).                                                                                              |
| Fact               | `Configuration/Source/Fact/`               | Source facts derived by `OXC` (`Analysis`, `Declaration`, `Member`, `Scan`, `Surface`, `Upstream`).                                                                                                |
| Model              | `Configuration/Source/Model/`              | Renders plans to `Model/*.md` and journals the run as a receipt.                                                                                                                                   |
| Plan               | `Configuration/Source/Plan/`               | Deterministic waves from declared effects: identity, dependencies, resources read and written.                                                                                                     |
| Policy             | `Configuration/Source/Policy/`             | Authority for operations that weaken a trust boundary (`Review`, `Permit`).                                                                                                                        |
| Receipt            | `Configuration/Source/Receipt/`            | Binds subject, payload and resulting bytes; answers `Satisfied` by digest.                                                                                                                         |
| Reach              | `Configuration/Source/Reach/`              | Walks the compiled tree from an entry set and reports reachable files and bytes.                                                                                                                   |
| Layout             | `Configuration/Source/Layout/`             | Path facts (`Dependency`, `Target`, `Source`, `Out`, `Extension`) and the [`Land`][Land] 🏞️ layout.                                                                                                |
| Flavor             | `Configuration/Source/Flavor.rs`           | The closed set of products [Rest][Rest] ⛱️ can build and its declared spellings.                                                                                                                   |
| Boundary           | `Configuration/Source/Boundary/`           | Product-plane boundary gate; refuses research/driver references (`rest_boundary refused`).                                                                                                         |
| Assembly           | `Configuration/Source/Assembly.rs`         | Composite assembly: materials, requires and provides.                                                                                                                                              |
| Flag               | `Configuration/Source/Flag.rs`             | Boolean environment gates; true only when the variable is the literal `true`.                                                                                                                      |
| Build (walk)       | `Configuration/Source/Build.rs`            | The per-entry operation the default walk calls: compiles one TypeScript file with the default compiler options and returns a one-entry map; a directory walk is the caller's job.                  |
| Land               | `Configuration/Source/Land.rs`             | The `Land` verb: compiles Land's own Element `TypeScript` into `Target/Land`.                                                                                                                      |
| Build Script       | `Configuration/Build.rs`                   | Bakes `CARGO_PKG_VERSION`, compiles the runtime and script `TypeScript` to `JavaScript` in `OUT_DIR` with the in-process `OXC` pipeline.                                                           |
| Build Helpers      | `Configuration/Build/`                     | Build-script helpers (`Compile`, `Runtime`, `Scripts`, `Walk`).                                                                                                                                    |
| NPM Module         | `Configuration/Source/NPM/Index.ts`        | The package's `main`: `run()` and `getVersion()` over the platform binary.                                                                                                                         |
| NPM CLI            | `Configuration/Source/Bin/Rest.ts`         | The [`Rest`][Rest] ⛱️ command wrapper: locates the binary beside itself and passes the exit status through.                                                                                        |
| Package Script     | `Configuration/Source/prepublishOnly.sh`   | Compiles `NPM` and `Bin` with [Rest][Rest] ⛱️ itself into `Target/NPM` and `Target/Bin`.                                                                                                           |
| Release Script     | `prepublishOnly.sh`                        | Builds the release binary for the detected target triple and copies it to `bin/`.                                                                                                                  |
| Model Projections  | `Model/*.md`                               | `Channels`, `Commands`, `Conditions`, `Extensions`, `Proxies`, `Receipts`, `Requirement`, `Schemas`, `Services`, `Workarounds`.                                                                    |
| Test Suites        | `Test/*.rs`                                | One integration suite per concern (compile, watch, server, facts, substitute, rewrite, style, NLS, worker, policy, plan, receipt, ...).                                                            |

---

## Project Structure 🗺️

```text
Element/Rest/
├── Configuration/
│   ├── Build.rs                 # Version bake + build-time TypeScript compile
│   ├── Build/                   # Build-script helpers (Compile, Runtime, Scripts, Walk)
│   └── Source/                  # Crate root, model, operations and CLI
│       ├── Library.rs           # Library root (LibraryRest) and module tree
│       ├── Main.rs              # Binary entry point
│       ├── CLI/
│       │   ├── Parser/          # Verb surface (Parser/Verb.rs) and defaults
│       │   ├── Path/            # Default walk, sequential/parallel, summary
│       │   └── Run/             # Dispatch (Run/Fn.rs), shared options and verb modules
│       │       ├── Build/       # Compile, Watch, Bundle, WorkbenchBundle, Artifact
│       │       ├── Inspect/     # Fact, Model, Reach, Explore, History
│       │       └── Service/     # Server, Provider, Store, Record
│       ├── Compiler/            # OXC pipeline: Stage + Lifecycle + Output
│       ├── Configuration/       # Request + Stage typed options, ModuleFormat
│       ├── Bundle/              # Workbench bundle protocol (Manifest, Workbench, Rolldown)
│       ├── Bundler/             # Rolldown wrapper and single-file transpile
│       ├── Server/              # Staged tree build: Staging, File, Dependency, Carry,
│       │                        #   Stylesheet, Generated, Map, Product, Polyfill, Tree
│       ├── Rewrite/             # Resource, Pass, Polyfill, Shapes, Webview, Program, ...
│       ├── Substitute/          # Contract, Install, Select, Infer, Type, Materialize
│       ├── Apply/               # Contract, define and fold application
│       ├── Artifact/            # Place, Copy, Inline, Realise, Server
│       ├── Extension/           # Catalog, Packages, Manifest, Compile
│       ├── Classify/            # Extension, source type, module format
│       ├── Style/               # lightningcss provider (Compile, Bundle)
│       ├── NLS/                 # Entry, Extract, Replace, Bundle, Generate, Metadata
│       ├── Worker/              # Bootstrap, Detect, Info, Kind
│       ├── Schema/              # VS Code TypeScript schema parser
│       ├── Fact/                # Source facts by OXC (Analysis, Scan, Surface, Upstream)
│       ├── Model/               # Projection emit
│       ├── Plan/                # Deterministic waves
│       ├── Policy/              # Trust-boundary authority (Review, Permit)
│       ├── Receipt/             # Digest proof
│       ├── Reach/               # Tree reachability
│       ├── Layout/              # Default and Land path facts
│       ├── Flavor.rs            # Closed product set
│       ├── Boundary/            # Product-plane boundary gate
│       ├── Assembly.rs          # Composite assembly
│       ├── Flag.rs              # Boolean environment gates
│       ├── NPM/Index.ts         # Package main (compiled by Rest)
│       ├── Bin/Rest.ts          # CLI wrapper (compiled by Rest)
│       └── prepublishOnly.sh    # Compiles NPM and Bin into Target/
├── Documentation/
│   ├── GitHub/                  # README, Architecture, DeepDive
│   └── Rust/                    # Cargo doc output
├── Generated/
│   └── Fact/                    # Generated fact tables (channels, commands, ...)
├── Model/                       # Generated projections (Channels, Commands, ...)
├── Test/                        # Integration and unit test targets
├── prepublishOnly.sh            # Release build for the target triple
├── package.json                 # @codeeditorland/rest
├── Cargo.toml
└── README.md
```

---

## In the Land Project 🔌

[**Rest**][Rest] ⛱️ is the build-time compiler and tree builder of the
[**Land**][Land] 🏞️ Code Editor. It reads the vendored `VS Code` tree, compiles
the modules [**Cocoon**][Cocoon] 🦋 loads and the tree [**Sky**][Sky] 🌌 mounts,
and produces the `land.rest.bundle.v1` workbench bundle.
[**Maintain**][Maintain] 💪🏻 orchestrates the build through `Rest Compile`,
`Rest Server` and `Rest WorkbenchBundle`; Maintain's `Compile` proc macro
(`Element/Maintain/Compile`) compiles `TypeScript` templates with
[Rest][Rest] ⛱️ as a library.

### Integration 🔗

| Consumer                    | How [Rest][Rest] ⛱️ Is Used                                                                                                                                                                                                                                                                                                |
| --------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [**Maintain**][Maintain] 💪🏻 | Invokes `Rest Compile`, `Rest Server` and `Rest WorkbenchBundle` as part of the Land build; its `Compile` proc macro (`Element/Maintain/Compile`) compiles `TypeScript` templates with [Rest][Rest] ⛱️ as a library; `Maintain Build --Variant <name>` drives one Variant (with `--Profile <name>` selecting the profile). |
| [**Cocoon**][Cocoon] 🦋     | Loads (`require()`s) the compiled `JavaScript` tree [Rest][Rest] ⛱️ produced from `Target/Microsoft/VSCode/out` and the compiled extensions.                                                                                                                                                                               |
| [**Sky**][Sky] 🌌           | Depends on `@codeeditorland/rest` and consumes the `land.rest.bundle.v1` manifest; loads the compiled workbench modules from `Target/Microsoft/VSCode`.                                                                                                                                                                    |
| [**Mountain**][Mountain] ⛰️ | Supplies the runtime RPCs the rewritten tree calls (`file:read`, `file:write`, `extensions:get`); runs the compiled server tree and desktop shell.                                                                                                                                                                         |
| [**Common**][Common] 🧑🏻‍🏭     | Shared type definitions, telemetry and utility functions used across the Land `Rust` infrastructure.                                                                                                                                                                                                                       |

---

## Getting Started 🚀

### Prerequisites 📦

- **`Rust`** 1.85.0 or later (edition 2024)
- No external bundler on `PATH`: `Configuration/Build.rs` compiles the runtime
  and script `TypeScript` with the in-process `OXC` pipeline, and bundling uses
  the `rolldown` crate.
- **`Node.js`** 24.22.3 or later and **npm** for the `@codeeditorland/rest`
  package
- A `VS Code` checkout at `Dependency/Microsoft/Dependency/Editor` for `Server`,
  `Fact`, `Model`, `Reach`, `Explore` and `History`

### Build 📦

```bash
cd Element/Rest
cargo build --release

# Debug binary used by Maintain's debug profiles
cargo build
```

The workspace builds into the repository's `Target/`; [Rest][Rest] ⛱️'s own
product tree is `Target/Microsoft/VSCode` beside the crate.

### Test 🧪

```bash
# Integration suites under Test/
cargo test
```

### CLI 📟

```sh
# walk: walk the tree and compile every matching TypeScript source
Rest Walk --Root . --Pattern .ts --Exclude node_modules --Parallel

# compile: one build over a selected root
Rest Compile --Input src --Output out --Target esnext --Module esmodule --Parallel

# watch: rebuild the changed file on every write
Rest Watch --Input src --Output out --Module esmodule

# watch: live workspace loop with reload
Rest Watch --Live --Port 35729 --Variant Mountain

# bundle one entry
Rest Bundle --Entry src/index.ts --Out dist/index.js --Format esm --Platform browser

# bundle the workbench for the Rest-Sky protocol
Rest WorkbenchBundle --Request request.json --Out Target/Bundle

# land: compile Land's own Element TypeScript with this compiler
Rest Land

# reach: report how much of the tree the entries reach
Rest Reach

# explore: generative exploration of the pinned source
Rest Explore

# model: re-emit the Element's Model projections from the store
Rest Model

# fact: derive the source facts into the store and Generated/Fact
Rest Fact

# history: replay one file's revisions over the pinned Editor's git history
Rest History src/vs/code/electron-main/app.ts --JSON

# server: compile the VS Code tree, place what it runs with, swap it in
Product=Server Rest Server

# artifact: place the server tree, or a candidate set from a JSON config
Rest Artifact
Rest Artifact --Config placement.json

# provider: print the provider-owned build defines as shell exports
Rest Provider
```

A bare [`Rest`][Rest] ⛱️ runs `Walk` with its defaults (`.`, `.ts`,
`node_modules`, sequential). `Product` selects the flavour: `Server` (default),
`Static`, `ExtensionHost`, `ExtensionHostWorker`, `Desktop` or `IPC` (aliases
`Web`, `Extension`, [`Worker`][Worker] 🍩, `Electron`). `Rest --help` prints the
14 PascalCase verbs.

### NPM Package 📦

```bash
# Install the package (resolves the platform binary as an optional dependency)
npm install @codeeditorland/rest

# Run the CLI wrapper
npx Rest --help
```

The platform binary is resolved at run time by the compiled CLI wrapper
(`Target/Bin/Rest.js`): `REST_BINARY_PATH` first, then the workspace target
builds, then `bin/Rest[.exe]`. There is no install-time script; the optional
`@codeeditorland/rest-<platform>-<arch>` packages are resolved by the package
manager. `Configuration/Source/prepublishOnly.sh` compiles the package's own
`TypeScript` with [Rest][Rest] ⛱️ itself (`REST_BINARY_PATH`, the workspace
target directory, then [`Rest`][Rest] ⛱️ on `PATH`); `prepublishOnly.sh` builds
the release binary for the detected target triple and copies it to `bin/`.

### As a Library 📦

```toml
[dependencies]
Rest = { git = "https://github.com/CodeEditorLand/Rest.git", branch = "Current" }
```

```rust
use Rest::{Compiler, Configuration};

let mut Config = Configuration::Request::Compiler::Struct::default();
Config.Module = "esmodule".to_string();
Config.ModuleFormat = Configuration::ModuleFormat::Enum::Parse("esmodule");

let Options = Configuration::Request::Compile::Struct {
    Config,
    Entry: vec![vec!["src".to_string()]],
    Exclude: vec!["node_modules".to_string(), ".d.ts".to_string()],
    Output: "out".to_string(),
    ..Configuration::Request::Compile::Struct::default()
};

Compiler::Lifecycle::Run::Fn::Fn(Options, false).await?;
```

### Key Dependencies 🧩

| Crate                                                                                                                      | Purpose                                                                |
| -------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `oxc_allocator`, `oxc_parser`, `oxc_semantic`, `oxc_transformer`, `oxc_codegen`                                            | The `TypeScript`/`JavaScript` compiler pipeline (`0.163.0`)            |
| `oxc_ast`, `oxc_ast_visit`, `oxc_span`, `oxc_syntax`                                                                       | AST types, visitors and spans (`0.163.0`)                              |
| `lightningcss`                                                                                                             | Stylesheet parse, transform and print                                  |
| `rolldown`                                                                                                                 | Workbench bundle and explicit bundling                                 |
| `rayon`                                                                                                                    | Parallel compilation across CPU cores                                  |
| `tokio`                                                                                                                    | Async runtime for the CLI, the server build and live reload            |
| `clap`                                                                                                                     | CLI argument parsing                                                   |
| `notify`                                                                                                                   | File-system watch notifications                                        |
| `walkdir`, `globset`, `regex`                                                                                              | Source discovery and include/exclude matching                          |
| `serde`, `serde_json`                                                                                                      | Option, manifest and fact serialization                                |
| `anyhow`, `tracing`, `tracing-subscriber`                                                                                  | Error reporting and diagnostics                                        |
| `sha2`, `hex`                                                                                                              | Bundle manifest digests                                                |
| `bbtree`, `Store`                                                                                                          | Workspace store for facts, projections and receipts                    |
| [`Common`][Common] 🧑🏻‍🏭, `Composite`, `Compositional`, `Hosted`, `Lexeme`, `Operational`, `Projective`, `Syntactic`, `Style` | Workspace substrates, assembly, lexemes and shared types               |
| `tsrs_core`, `tsrs_execute`                                                                                                | TypeScript declaration emission                                        |
| `pem`, `rcgen`, `rustls`, `rustls-pki-types`, `tokio-rustls`                                                               | Live-reload TLS                                                        |
| `Console` (optional, `Console` feature)                                                                                    | Internal development/research console; never enabled by product builds |

---

## Security 🔒

[`Rest`][Rest] ⛱️ enforces security at multiple layers:

| Layer                     | Mechanism                                                                                                                                                                                                                      |
| ------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| **Type safety**           | `Rust`'s compile-time type system validates all configuration and CLI-argument schemas through `Configuration/Source/Configuration/` and `Configuration/Source/CLI/` - malformed input is rejected before reaching build logic |
| **Memory safety**         | `Rust`'s ownership semantics eliminate buffer overflows, use-after-free, and data races without a garbage collector                                                                                                            |
| **Input validation**      | Structured deserialization via `serde` and `clap` validates all configuration inputs and CLI arguments at the boundary                                                                                                         |
| **Trust-boundary policy** | `Policy::Review::Fn` classifies operations that weaken a trust boundary and `Policy::Permit::Fn` requires a grant before one is realised - a migration cannot carry a downgrade forward as an ordinary transform               |
| **Digest proof**          | `Receipt::Satisfied` answers whether the text in hand is the realisation of a payload by digest, not by a marker comment someone can copy                                                                                      |
| **Atomic product swap**   | The server build writes to a staging sibling and swaps the previous tree aside, so an interrupted build cannot leave a half-written product in place                                                                           |
| **Compiler sandboxing**   | The `OXC`-backed pipeline operates on in-memory ASTs - no file-system access beyond the explicitly configured input/output roots                                                                                               |

---

## Compatibility 🔌

[`Rest`][Rest] ⛱️ is designed to be compatible with:

| Target                                          | Integration                                                                                          |
| ----------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| [**`Maintain`**][Maintain] 💪🏻                   | Invoked as a CLI/build step for compilation, tree build and workbench bundling                       |
| **`Dependency/Microsoft/Dependency/Editor`** 💻 | Reads VS Code `TypeScript`/`JavaScript` source and extensions as build input                         |
| [**`Cocoon`**][Cocoon] 🦋                       | Loads the compiled `JavaScript` tree [Rest][Rest] ⛱️ produced                                        |
| [**`Sky`**][Sky] 🌌                             | Resolves the product tree through the `@codeeditorland/rest` package and the bundle manifest         |
| [**`Mountain`**][Mountain] ⛰️                   | Supplies the runtime RPCs the rewritten tree calls; runs the server tree and desktop shell           |
| [**`Maintain`**][Maintain] 💪🏻 `Compile`         | Compiles `TypeScript` templates with [Rest][Rest] ⛱️ as a library through `Element/Maintain/Compile` |
| [**`Common`**][Common] 🧑🏻‍🏭                       | Shared trait implementations, telemetry and type definitions                                         |

---

## API Reference 📖

- **[`Rust` API Documentation](https://rust.documentation.rest.editor.land/)**
- **[`@codeeditorland/rest`](https://www.npmjs.com/package/@codeeditorland/rest)** -
  package entry (`run`, `getVersion`) and the [`Rest`][Rest] ⛱️ CLI wrapper
- [Model Projections](https://github.com/CodeEditorLand/Rest/tree/Current/Model/) -
  `Channels.md`, `Commands.md`, `Conditions.md`, `Extensions.md`, `Proxies.md`,
  `Receipts.md`, `Requirement.md`, `Schemas.md`, `Services.md`, `Workarounds.md`
- [Documentation/GitHub](https://github.com/CodeEditorLand/Rest/tree/Current/Documentation/GitHub/) -
  architecture and deep-dive notes
- [Architecture](./Documentation/GitHub/Architecture.md) - architecture
  diagrams, CLI, and integration points
- [DeepDive](./Documentation/GitHub/DeepDive.md) - module map, tree build
  pipeline, and bundle protocol
- [RestSkyBundleProtocol](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/RestSkyBundleProtocol.md) -
  `land.rest.bundle.request.v1` / `land.rest.bundle.v1` contract

---

## Related Documentation 📖

- [Architecture Overview](https://Editor.Land/Doc/architecture) - Land system
  architecture
- [Why `Rust`](https://Editor.Land/Doc/why-rust) - Why `Rust` for Land
  infrastructure
- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md) -
  complete documentation index
- [Building](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/Building.md) -
  build commands and the single-Variant build model
- [BuildPipeline](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/BuildPipeline.md) -
  build pipeline integration
- [RestSkyBundleProtocol](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/RestSkyBundleProtocol.md) -
  bundle request and manifest contract
- [RustInfrastructure](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/RustInfrastructure.md) -
  `Rust` backend components
- [CHANGELOG](https://github.com/CodeEditorLand/Rest/tree/Current/CHANGELOG.md) -
  version history
- [**Water**][Water] 💧 - Retired `VS Code` parity research archive (excluded
  from the workspace) - [GitHub](https://github.com/CodeEditorLand/Water)
- [**Maintain**][Maintain] 💪🏻 - build system and development runner -
  [GitHub](https://github.com/CodeEditorLand/Maintain)
- [**Mountain**][Mountain] ⛰️ - main application process -
  [GitHub](https://github.com/CodeEditorLand/Mountain)
- [**Cocoon**][Cocoon] 🦋 - extension host -
  [GitHub](https://github.com/CodeEditorLand/Cocoon)
- [**Sky**][Sky] 🌌 - workbench UI layer -
  [GitHub](https://github.com/CodeEditorLand/Sky)
- [**SideCar**][SideCar] 🚃 - prebuilt Node sidecar -
  [GitHub](https://github.com/CodeEditorLand/SideCar)
- [**Common**][Common] 🧑🏻‍🏭 - shared abstract foundation -
  [GitHub](https://github.com/CodeEditorLand/Common)

---

## License ⚖️

This project is released into the public domain under the **Creative Commons CC0
Universal** license. You are free to use, modify, distribute, and build upon
this work for any purpose, without any restrictions. For the full legal text,
see the [`LICENSE`](https://github.com/CodeEditorLand/Rest/tree/Current/LICENSE)
file.

---

## Changelog 📜

Stay updated with our progress! See
[`CHANGELOG.md`](https://github.com/CodeEditorLand/Rest/tree/Current/CHANGELOG.md)
for a history of changes.

---

## Funding & Acknowledgements 🙏🏻

[**Land**][Land] 🏞️ is proud to be an open-source endeavor. Our journey is
significantly supported by the organizations and projects that believe in the
future of open-source software.

This project is funded through
[NGI0 Commons Fund](https://NLnet.NL/commonsfund), a fund established by
[NLnet](https://NLnet.NL) with financial support from the European Commission's
[Next Generation Internet](https://ngi.eu) program. Learn more at the
[NLnet project page](https://NLnet.NL/project/Land).

<table>
	<thead>
		<tr>
			<th align="left">
				<strong>
					Land
				</strong>
			</th>
			<th align="left">
				<strong>
					PlayForm
				</strong>
			</th>
			<th align="left">
				<strong>
					NLnet
				</strong>
			</th>
			<th align="left">
				<strong>
					NGI0 Commons Fund
				</strong>
			</th>
		</tr>
	</thead>
	<tbody>
		<tr>
			<td align="left" valign="middle">
				<a href="https://editor.land">
					<img width="60" src="https://raw.githubusercontent.com/CodeEditorLand/Asset/refs/heads/Current/Logo/Land.svg" alt="Land" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://PlayForm.Cloud">
					<img width="76" src="https://raw.githubusercontent.com/PlayForm/Asset/refs/heads/Current/Logo/PlayForm.svg" alt="PlayForm" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL">
					<img width="240" src="https://NLnet.NL/logo/banner.svg" alt="NLnet" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL/commonsfund">
					<img width="240" src="https://NLnet.NL/image/logos/NGI0CommonsFund_tag_black_mono.svg" alt="NGI0 Commons Fund" />
				</a>
			</td>
		</tr>
	</tbody>
</table>

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Rest) |
[Report an Issue](https://github.com/CodeEditorLand/Rest/issues)

---

## Reference Links 🔗

[Air]: https://GitHub.Com/CodeEditorLand/Air
[Cache]: https://GitHub.Com/CodeEditorLand/Cache
[Cocoon]: https://GitHub.Com/CodeEditorLand/Cocoon
[Common]: https://GitHub.Com/CodeEditorLand/Common
[Echo]: https://GitHub.Com/CodeEditorLand/Echo
[Editor]: https://GitHub.Com/DependencyCodeEditorLand/Editor
[Exchange]: https://GitHub.Com/CodeEditorLand/Exchange
[Grove]: https://GitHub.Com/CodeEditorLand/Grove
[Land]: https://GitHub.Com/CodeEditorLand/Land
[Maintain]: https://GitHub.Com/CodeEditorLand/Maintain
[Mist]: https://GitHub.Com/CodeEditorLand/Mist
[Mountain]: https://GitHub.Com/CodeEditorLand/Mountain
[Rest]: https://GitHub.Com/CodeEditorLand/Rest
[SideCar]: https://GitHub.Com/CodeEditorLand/SideCar
[Sky]: https://GitHub.Com/CodeEditorLand/Sky
[Vine]: https://GitHub.Com/CodeEditorLand/Vine
[Water]: https://GitHub.Com/CodeEditorLand/Water
[Wind]: https://GitHub.Com/CodeEditorLand/Wind
[Worker]: https://GitHub.Com/CodeEditorLand/Worker
