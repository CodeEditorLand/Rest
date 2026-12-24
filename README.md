# **Rest**

**Plane / Owner** - Product plane, owner `Rest`: consumes observed/classified
`RouteState` rows and generated contracts; never reads `Research/Keys`, driver
crates or `Research/` artifacts; boundary audited by `Maintain::Boundary`
(`MaintainBoundary` / `ElementBoundary` gates).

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

The `TypeScript` Compiler and Server Build Pipeline for `Land` ⛱️

> **`VS Code` ships a `TypeScript` source tree and expects a build toolchain to
> turn it into the modules the editor runs. Without one native pipeline, every
> consumer would reinvent parsing, transformation, module resolution,
> localization, stylesheet compilation and provider placement - and each
> reinvention would drift from the tree the others load. `Rest` is that
> pipeline: one compiler on `OXC`, one typed option surface, one staged product
> tree.**

_"One parse per file, one process per build, and no `Node.js` process in the hot
path."_

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](https://github.com/CodeEditorLand/Rest/tree/Current/LICENSE)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Rust Version](https://img.shields.io/badge/Rust-1.95+-orange.svg)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/Edition-2024-blue.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![NPM Version](https://img.shields.io/npm/v/@codeeditorland/rest.svg)](https://www.npmjs.com/package/@codeeditorland/rest)
[![Node.js](https://img.shields.io/badge/Node.js-24+-339933.svg)](https://nodejs.org/)

**[`Rust` API Documentation](https://rust.documentation.rest.editor.land/)** 📖

**[`@codeeditorland/rest`](https://www.npmjs.com/package/@codeeditorland/rest)**
📦

---

## Overview 📋

**Rest** is the `TypeScript`/`JavaScript` compiler and server build pipeline for
the **Land** Code Editor. It owns the compiled `VS Code` tree: it compiles the
pinned `VS Code` source tree (`Dependency/Microsoft/Dependency/Editor`) into the
modules **Cocoon** (which hosts the vanilla extension host) and **Sky** load at
run time - parsing, transforming and generating with **OXC** in one `Rust`
process, with no `Node.js` process in the hot path. The same crate compiles the
`VS Code` server tree into `Target/Microsoft/VSCode` and places the provider
modules, rewrites, stylesheets and generated artefacts the tree runs with.

Rest is what brings the `VS Code` workbench to Land. The compiled tree carries
the editor UI, the workbench services and the extension host. That is what lets
Land run `VS Code` extensions, language features, themes and keybindings.

The same crate builds the `VS Code` server tree for browser and remote workbench
variants. It also derives the facts and models the other Elements read as data.

The crate is a bounded set of modules rather than one pipeline function:

- **`Compiler`** - one file from source text to `JavaScript`: parse, transform
  and generate under one allocator, so the AST never outlives the arena it was
  parsed into.
- **`Configuration`** - the typed options every pass reads, one shape per
  question, with defaults beside the struct that owns the field.
- **`Server`** - the staged server build and its ordered phases (`Staging`,
  `File`, `Dependency`, `Carry`, `Stylesheet`, `Generated`, `Map`).
- **`Style`, `NLS`, `Worker`, `Rewrite`, `Substitute`, `Artifact`, `Configure`,
  `Expose`, `Apply`, `Realize`** - the surface operations that make upstream's
  modules resolve and run under `Land`.
- **`Fact`, `Model`, `Plan`, `Receipt`, `Policy`** - the derived data, the
  Element's `Model/*.md` projections, deterministic wave ordering, and the
  digest proof that a realisation is the payload that was applied.
- **`CLI`** - one clap surface, one dispatcher, and the walk the default path
  runs.

**Rest is engineered to:**

1. **Compile at Native Speed** - Expose the `OXC` pipeline as a `Rust` library
   and CLI: one parse per file, `rayon` across cores, no `Node.js` fallback.
2. **Own the Compiled Tree** - Compile the `VS Code` server tree into
   `Target/Microsoft/VSCode`, swap it in atomically, and carry the extensions,
   product metadata, stylesheets and generated artefacts beside `out/` for
   Cocoon's vanilla extension host and Sky's workbench.
3. **Keep Options Typed** - Every configuration and CLI-argument type lives in
   `Configuration/` and `CLI/`, so malformed input is rejected before it reaches
   build logic.
4. **Place What the Tree Runs With** - Substitute provider modules, rewrite
   upstream URLs, wrap workers, extract and replace NLS strings, and copy or
   inline artefacts by declared contract rather than by shell script.
5. **Derive Facts and Projections** - Read the pinned source once with `OXC` and
   write the fact tables and `Model/*.md` projections other Elements consume as
   data.

---

## Key Features ⛱️

- **OXC Compiler.**

    `Compiler::Stage::Compile::Compile` takes a file's text to its output path through
    parse, transform and generate in one block. The allocator and the AST it
    owns are dropped together before the next file is read. A parse, transform
    or codegen failure becomes an `anyhow` error naming the stage. `Build::Fn`
    performs a real compile (not a stub); `Walk` fixes cover the walk edge
    cases; `Mangle`, `StripComments` and `Minify` are first-class flags; and
    extension user roots are included when compiling extension trees.

- **Typed Configuration.**

    `Configuration` declares one option shape per question (`Compiler`,
    `Compile`, `Parse`, `Transform`, `Generate`, `Bundle`, `NLS`, `Worker`,
    `Profile`, `ModuleFormat`, `Effective`). The pipeline derives a stage's
    options from the compiler's options in one place (`Parse::Fn`,
    `Transform::Fn`, `Generate::Fn`), so an option cannot be defaulted in one
    pass and patched in another.

- **Compile and Watch.**

    `Rest Compile` builds a selected root with `--Input`, `--Output`,
    `--Target`, `--Module`, `--SourceMaps`, `--UseDefineForClassFields`,
    `--Parallel`, `--Exclude`, `--Minify`, `--Mangle` and `--StripComments`.
    `Rest Watch` recompiles one changed file on every write using the same
    options value. There is no exclusion flag, because a watched rebuild
    rebuilds the file that changed. The live watch `Pipeline` runs
    `Substitute::Install` as part of its rewrite pass.

- **Server Build.**

    `Rest Server` compiles the `VS Code` server tree and swaps it into place
    from a staging sibling. An interrupted swap restores the previous tree. It
    runs the phases that carry extensions, scan dependencies, bundle
    stylesheets, write generated artefacts and map the tree. The layout is one
    value (`Layout::Struct`): `src` in, `Target/Microsoft/VSCode` out, `out/`
    and `extensions/` beside it. The rewritten output includes
    `ExtHostShim.Written` alongside the builtin, search, telemetry and asset
    rewrite outputs. The `vsda` package is omitted from the placed runtime
    dependencies: the workspace copy is a stub with no `validator`/`signer`
    exports, so the server takes its no-vsda path (`_vsdaMod = null`) and
    accepts an unsigned WebSocket handshake; the build prints `vsda\tomitted`
    naming that consequence.

- **Product Flavours.**

    `Flavor::Enum` is the closed set of products Rest can build: `Server` (the
    node server, which serves the tree itself), `Static` (the static tree),
    `ExtensionHost`, `ExtensionHostWorker`, `Desktop` (legacy, kept for
    measurement) and `IPC` (the static workbench served over Tauri IPC with the
    node extension host). An unknown spelling is reported and the run ends -
    never defaulted.

- **Stylesheet Provider.**

    `Style` is the half of the compilation surface `OXC` cannot cover.
    `lightningcss` parses, transforms and prints CSS, so stylesheet compilation
    lives beside the `JavaScript` provider rather than inside it
    (`Style::Compile`, `Style::Bundle`).

- **Localization Passes.**

    `NLS` extracts localizable entries from source, replaces `localize(...)`
    calls with their values, bundles one language and writes the metadata
    `VS Code`'s loader reads (`Entry`, `Extract`, `Replace`, `Bundle`,
    `Generate`, `Metadata`). Extraction is lexical, so a key in a comment is not
    a key.

- **Worker Wrapping.**

    `Worker` wraps one worker file for its context. `Detect` finds a worker,
    `Kind` names its kind, `Bootstrap` prepends the bootstrap that kind needs,
    and `Info` carries the facts a detected worker exposes.

- **Bundling.**

    `Bundle::Mode::Enum` names the four builds: `SingleFile` (the default),
    `Bundle` (concatenate entries), `Watch` (a watch-mode request that currently
    runs one build; live file watching is `Rest Watch`) and `Rolldown` (an
    explicitly selected bundler, never a fallback). The builder runs the mode;
    the configuration shape is shared with single-file compilation.
    `Rest WorkbenchBundle --Request <path> --Out <dir>` is the Rest-Sky
    workbench producer: it validates a `land.rest.bundle.request.v1`, bundles
    the selected workbench entry with Rolldown, and publishes `manifest.json`
    plus the produced files (see
    `Documentation/GitHub/RestSkyBundleProtocol.md`).

- **Upstream Rewrites.**

    `Rewrite` keeps compiled upstream modules resolving under `Land`: `Loader`
    (the workbench loader's base URL), `Worker` (worker-entry URLs), `Icon`
    (stylesheet and file-icon URL chains) and `OutputFolder` (the lazy
    output-folder rejection). `Loader` and `Worker` find their constructions by
    AST shape. `Icon` and `OutputFolder` anchor on exact emitted text. Each
    records `Absent` rather than a silent miss. The polyfill rewrites cover
    `FileProtocol` (routes to `extensions:get` / `file:read`), `IPCRenderer`
    (real Tauri listeners and event mapping), `Process` (nativeHost commands),
    `Search` (`clearCache`), host-aware `Webview` (`BlobScript` and CSP),
    `CELExposeAccessor` (exposes `OutputChannelRegistry`, `Decorations`,
    `TerminalLinkProvider`/`TerminalCompletion`/`TerminalQuickFix`/
    `TerminalProfile`, `Comment`/`CommentService` (`ICommentService`),
    `Webview`/`WebviewService` (`IWebviewService`) and their `*Service` aliases)
    and `ModuleBootstrap` (the MessagePort pair).

- **Typed Substitutions.**

    `Substitute` holds the replacement contracts as data: an original module, a
    provider module, the exports that must survive, and a companion copy that
    places the provider. `Materialize` turns a contract into a re-export module.
    `Select` finds the contract that owns a module. `Apply` walks a root and
    writes a module only when its bytes differ. `Substitute::Install` places the
    real providers the compiled tree runs with - 4 realised contracts across 3
    providers: the telemetry service (`CELTelemetryService.js`, forwarding to
    Mountain's `customEndpointTelemetry:publicLog*` handlers), both workbench
    update variants (`CELUpdateService.js`, calling Mountain's
    `update:checkForUpdates`/`downloadUpdate`/`applyUpdate`/`quitAndInstall`/
    `isLatestVersion`/`_applySpecificUpdate` handlers), and the extension
    gallery (`CELGalleryService.js`, extending the copied
    `CELNativeExtensionGalleryService.js` and calling Mountain's `extensions:*`
    handlers). It also runs in the live watch `Pipeline`. `Rewrite::Telemetry`
    rewrites the upstream 1DS endpoint modules.

- **Artifact Placement.**

    `Artifact` puts a provider module where the contract expects it. `Place`
    realises a declared candidate set. `Copy` copies one file or tree, skipping
    entries already matching by size and time. `Inline` writes a
    `data:text/javascript,` body. `Realise` turns a chosen candidate into an
    outcome. `Server` derives the server tree's placements from `Layout`.

- **Extension Manifest Derivation.**

    `Extension` produces one document describing every extension the product can
    see: id, directory and manifest with NLS placeholders resolved, read from
    the extension roots (`Catalog`, `Packages`).

- **Source Facts.**

    `Fact` derives what the pinned source declares by `OXC`: services,
    consumers, channels, commands, keybindings, state families, events,
    conditions, proxies and schemas, plus the mine tables. One scan writes every
    table; a review claim survives re-mining. The VS Code TypeScript schema
    parser (`Schema`) also lives here: it derives the language-feature model
    from `languageFeatures.ts`, `extHost.api.impl.ts` and `vscode.d.ts`, and
    owns `API`, `Inventory`, `Protocol`, `Types`, `Unified` and the procedural
    `Fixture`. `Fact::VSCodeSchema` runs as a side pass in `CLI::Run::Fact` and
    writes `Generated/Fact/vscode-schema.json`, `vscode-api.json`,
    `vscode-protocol.json`, `vscode-types.json` and `vscode-dts.json` beside the
    existing tables without changing them. The generated fact-tree side passes
    (`facts-tree`, which carries the scanned `promptLocations` and `constants`
    tables, plus `routeShell`, `lifecyclePhase`, `effectClaims`, `tauriConfig`
    and `vscodeSchema`) are required: a failure fails `Rest facts` rather than
    leaving a partial fact tree for `Maintain Infer` or
    `Maintain Build   Mountain`.

- **Model Projections.**

    `Model::Emit` renders each `Plan` to text, writes `Model/*.md` beside Rest's
    source, records the requirements the plans generated and journals the run as
    a `Receipt` and `Receipts.md`. The store is working state; git holds text a
    reviewer can diff.

- **Policy and Receipts.**

    `Policy` classifies operations that weaken a trust boundary and requires a
    grant before one is realised (`Review`, `Permit`). `Receipt` binds a
    subject, the payload applied and the resulting bytes. It answers whether the
    text in hand **is** that realisation by digest rather than by a marker
    comment.

- **Reach and Explore.**

    `Reach` walks the compiled tree from a declared entry set and reports how
    much of it is reachable in files and bytes. `Explore` measures the source
    tree instead: contexts, typed holes, entry reach, source SCCs and the
    stepwise generative sequence.

- **Build-Time TypeScript.**

    `Configuration/Build.rs` compiles the crate's own typed sources
    (`Inline/Runtime/*.ts` and `Rewrite/Program/**/*.ts`) to `JavaScript` in
    `OUT_DIR` with the in-process `OXC` pipeline and includes the result. What
    the emitter uses is compiled code, not a hand-written string.

- **Self-Hosted NPM Package.**

    `@codeeditorland/rest` ships the compiled binary and a thin CLI wrapper.
    `Configuration/Source/prepublishOnly.sh` compiles the package's own
    `TypeScript` (`NPM/Index.ts`, `Bin/Rest.ts`) with Rest itself into
    `Target/NPM` and `Target/Bin`. `postinstall.js` detects platform and
    architecture and resolves the matching optional dependency.

- **Test Harnesses.**

    `Test/` holds one integration suite per concern (compile, watch, server,
    facts, substitute, rewrite, style, NLS, worker, policy, plan, receipt, reach
    and more), run with `cargo test`.

---

## Core Architecture Principles 🏗️

| Principle                    | Description                                                                                                                                                              | Key Components                                            |
| ---------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | --------------------------------------------------------- |
| **OXC Is the Compiler**      | Parsing, transformation and code generation are native `OXC` calls. `Rolldown` is the explicitly selected bundler, never a fallback.                                     | `Compiler`, `Bundle::Mode`, `Configuration`               |
| **One Parse Per File**       | The allocator and the AST it owns are dropped together at the end of one compile block. Nothing re-parses a file to check it.                                            | `Compiler::Stage::Compile::Compile`, `Compiler::Stage::Parse::Compile`            |
| **Typed Options Everywhere** | Every configuration and CLI shape lives in `Configuration/` or `CLI/`; a stage derives its options from the compiler's options in one place.                             | `Configuration`, `CLI::Options`, `Configuration::Profile` |
| **One Layout, One Value**    | The two trees and three directory names a run rests on are one `Layout::Struct`; a run cannot take the target tree from one place and `out` from another.                | `Layout`, `Layout::Default`, `Server`                     |
| **Staged Atomic Product**    | A build writes to `Target/Microsoft/VSCode.staging`, swaps the previous tree aside, and only then replaces it - an interrupted build leaves the previous tree untouched. | `Server::Staging`, `Layout::Default`                      |
| **Refusal Over Guess**       | A rewrite construction that is absent is `Absent`; an unknown product spelling ends the run; a trust-boundary operation without a grant is refused.                      | `Rewrite::Contract::Outcome::Enum`, `Flavor`, `Policy`                    |
| **Bytes Are the Proof**      | `Apply` writes only when the bytes differ; `Receipt` answers by digest, not by a marker comment; facts are written as artefacts a consumer reads rather than greps.      | `Apply`, `Receipt`, `Fact`                                |
| **Deterministic Order**      | A pass declares the passes it must follow and the resources it reads and writes; `Plan` orders the set into waves instead of relying on array positions or comments.     | `Plan`, `Model`                                           |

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
        CLI["CLI::Dispatch<br/>compile / watch / server / land"]:::compile
        Config["Configuration - typed options"]:::compile
        Compiler["Compiler - parse → transform → generate"]:::compile
        Bundle["Bundle - SingleFile / Bundle / Watch / Rolldown"]:::compile
        CLI --> Config
        Config --> Compiler
        Config --> Bundle
    end

    subgraph SURFACE["Surface Operations"]
        Style["Style - lightningcss"]:::surface
        NLS["NLS - extract / replace / bundle"]:::surface
        Worker["Worker - detect / wrap"]:::surface
        Rewrite["Rewrite - Loader / Worker / Icon / OutputFolder"]:::surface
        Substitute["Substitute - contracts / materialise"]:::surface
        Artifact["Artifact - place / copy / inline"]:::surface
        Configure["Configure - EditContext / Terminal"]:::surface
        Expose["Expose - workbench accessor"]:::surface
    end

    subgraph SERVER["Server - staged product"]
        Staging["Staging - build then atomic swap"]:::server
        Carry["Carry / Dependency / Stylesheet"]:::server
        Generated["Generated / Map / File"]:::server
        Staging --> Carry --> Generated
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
        Target["Target/Microsoft/VSCode<br/>out/ + extensions/ + product.json"]:::server
        Store["Target/Store<br/>facts + projections"]:::data
    end

    subgraph CONSUMERS["Consumers"]
        Cocoon["Cocoon - extension host"]:::external
        Sky["Sky - workbench UI"]:::external
        Mountain["Mountain - server + desktop shell"]:::external
        SideCar["SideCarServe - launches serve.js"]:::external
        Water["Water - Compile::Probe! (Rest as library)"]:::external
        Maintain["Maintain - build orchestration"]:::external
    end

    Editor --> CLI
    Compiler --> SURFACE
    SURFACE --> SERVER
    SURFACE --> DATA
    SERVER --> Target
    DATA --> Store
    Target --> Cocoon
    Target --> Sky
    Target --> Mountain
    Target --> SideCar
    Target --> Water
    Maintain --> CLI
    CLI --> Store
```

**Connection paths:**

| Path                       | Protocol / Mechanism                     | Use Case                                                             |
| -------------------------- | ---------------------------------------- | -------------------------------------------------------------------- |
| `Maintain` 💪🏻 → `Rest` ⛱️  | CLI invocation                           | Build orchestration; profiles set `Product` / `Variant` / `Pack`     |
| `Editor` 📄 → `Rest` ⛱️    | File-system read                         | Source input - VS Code `TypeScript`/`JavaScript` tree and extensions |
| `Rest` ⛱️ → `Cocoon` 🦋    | File-system write                        | Writes the compiled tree `Cocoon` loads                              |
| `Rest` ⛱️ → `Sky` 🌌       | Package tree (`Target/Microsoft/VSCode`) | `@codeeditorland/rest` resolves the tree `Sky` bundles from          |
| `Rest` ⛱️ → `SideCar` 🚃   | `serve.js` + tree on disk                | `SideCarServe` runs the server tree `Rest Server` produced           |
| `Rest` ⛱️ → `Water` 💧     | In-process library call                  | `Compile::Probe!` compiles probe `.ts` with Rest as a library        |
| `Rest` ⛱️ → `Store` 🗃️     | `Knowledge.redb` + `Model/*.md`          | Published artefact digest, fact tables and projections               |
| `Rest` ⛱️ → `OXC`          | Direct call                              | `TypeScript` 5.x parsing, transformation and code generation         |
| `Rest` ⛱️ → `Rolldown`     | In-process library (explicit mode)       | `Bundle::Mode::Rolldown` and the `WorkbenchBundle` producer          |
| `Rest` ⛱️ → `lightningcss` | Direct call                              | Stylesheet parse, transform and print                                |

---

## Key Components 🧩

| Component         | Path                                     | Description                                                                                                                                                                                        |
| ----------------- | ---------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Library Entry     | `Configuration/Source/Library.rs`        | Declares the crate's bounded contexts and re-exports them under `Rest::*` names.                                                                                                                   |
| Binary Entry      | `Configuration/Source/Main.rs`           | The only executable target: registers reducers, brings up telemetry and hands the process to `CLI::Dispatch`.                                                                                      |
| CLI Surface       | `Configuration/Source/CLI/Command.rs`    | The one clap surface: `compile`, `watch`, `land`, `reach`, `explore`, `model`, `facts`, `server`, `artifact`, `WorkbenchBundle` and walk flags.                                                    |
| CLI Dispatch      | `Configuration/Source/CLI/Dispatch.rs`   | The one branch over the verbs; each verb is its own module (`Compile`, `Watch`, `Server`, `Artifact`, `Fact`, `Model`, ...).                                                                       |
| CLI Options       | `Configuration/Source/CLI/Options.rs`    | The walk options (`Exclude`, `Parallel`, `Pattern`, `Root`, `Separator`) turned into owned values once.                                                                                            |
| OXC Compiler      | `Configuration/Source/Compiler.rs`       | Options, running totals and the one `Compile` method: parse, transform and generate under one allocator.                                                                                           |
| Compiler Run      | `Configuration/Source/Compiler/Run.rs`   | Walks entries, compiles each file, reports diagnostics, summary and failure.                                                                                                                       |
| Compiler Watch    | `Configuration/Source/Compiler/Watch.rs` | Rebuilds the changed file on every write under the watched root.                                                                                                                                   |
| Configuration     | `Configuration/Source/Configuration.rs`  | The typed option shapes every pass reads, plus `ModuleFormat`.                                                                                                                                     |
| Bundle            | `Configuration/Source/Bundle.rs`         | The bundler entry answer and its relations: `Builder`, `Entry`, `Manifest`, `Mode`, `Outcome`, `Rolldown`, `Workbench`.                                                                            |
| Server            | `Configuration/Source/Server.rs`         | The `server` verb's orchestration: gates, staging, compile and the ordered phases.                                                                                                                 |
| Server Phases     | `Configuration/Source/Server/`           | `Staging`, `File`, `Dependency`, `Carry`, `Stylesheet`, `Generated`, `Map`.                                                                                                                        |
| Style             | `Configuration/Source/Style.rs`          | CSS compilation provider over `lightningcss` (`Compile`, `Bundle`).                                                                                                                                |
| NLS               | `Configuration/Source/NLS.rs`            | Localization passes: `Entry`, `Extract`, `Replace`, `Bundle`, `Generate`, `Metadata`.                                                                                                              |
| Worker            | `Configuration/Source/Worker.rs`         | Worker detection, kind, bootstrap and facts.                                                                                                                                                       |
| Rewrite           | `Configuration/Source/Rewrite.rs`        | `Loader`, `Worker`, `Icon`, `OutputFolder` rewrites, shared `Outcome` and `Placement`/`Witness`.                                                                                                   |
| Substitute        | `Configuration/Source/Substitute.rs`     | Typed substitution contract, materialisation and moved contracts (`Contract`, `Select`, `Infer`, `Type`, `Materialize`).                                                                           |
| Apply             | `Configuration/Source/Apply.rs`          | Walks a root, asks `Substitute::Select` which contract owns each module and writes only when the bytes differ.                                                                                     |
| Realize           | `Configuration/Source/Realize.rs`        | The dispatcher: wholesale replacements first, additive operations composed in order.                                                                                                               |
| Artifact          | `Configuration/Source/Artifact.rs`       | Placement: `Place`, `Copy`, `Inline`, `Realise`, `Server`.                                                                                                                                         |
| Configure         | `Configuration/Source/Configure.rs`      | Flips a registered option's default by name (`EditContext`) or schema id (`Terminal`).                                                                                                             |
| Expose            | `Configuration/Source/Expose.rs`         | Adds the import and call that hand `IInstantiationService` and `IWorkbench` to the shell.                                                                                                          |
| Patch             | `Configuration/Source/Patch.rs`          | Validated, ordered, non-overlapping byte-range edits on one source revision.                                                                                                                       |
| Extension         | `Configuration/Source/Extension.rs`      | Derives the extension manifest document from the extension roots (`Catalog`, `Packages`).                                                                                                          |
| Fact              | `Configuration/Source/Fact.rs`           | Source facts derived by `OXC`: services, channels, commands, keybindings, state families, events, conditions, proxies, schemas; side passes include `VSCodeSchema`.                                |
| Schema            | `Configuration/Source/Schema.rs`         | The VS Code TypeScript schema parser: `languageFeatures.ts`, `extHost.api.impl.ts` and `vscode.d.ts` (`API`, `Inventory`, `Protocol`, `Types`, `Unified`) plus the procedural `Fixture` generator. |
| Model             | `Configuration/Source/Model.rs`          | Renders plans to `Model/*.md`, records requirements, journals the run as a receipt.                                                                                                                |
| Plan              | `Configuration/Source/Plan.rs`           | Deterministic waves from declared effects: identity, dependencies, resources read and written.                                                                                                     |
| Policy            | `Configuration/Source/Policy.rs`         | Closed list of operations, the smaller trust-boundary set, and the grant a caller must present.                                                                                                    |
| Receipt           | `Configuration/Source/Receipt.rs`        | Binds subject, payload and resulting bytes; answers `Satisfied` by digest.                                                                                                                         |
| Reach             | `Configuration/Source/Reach.rs`          | Walks the compiled tree from an entry set and reports reachable files and bytes.                                                                                                                   |
| Layout            | `Configuration/Source/Layout.rs`         | The five path facts one run rests on (`Dependency`, `Target`, `Source`, `Out`, `Extension`).                                                                                                       |
| Flavor            | `Configuration/Source/Flavor.rs`         | The closed set of products Rest can build and its declared spellings.                                                                                                                              |
| Build (walk)      | `Configuration/Source/Build.rs`          | The per-entry operation the default walk calls: compiles one TypeScript file with `Compiler::Stage::Compile::Compile` and returns a `(source, emitted)` map; a directory walk is the caller's job.         |
| Land              | `Configuration/Source/Land.rs`           | The `land` verb: compiles Land's own Element `TypeScript` into `Target/Land`.                                                                                                                      |
| Build Script      | `Configuration/Build.rs`                 | Bakes `CARGO_PKG_VERSION`, compiles `Inline/Runtime` and `Rewrite/Program` to `JavaScript` with the in-process `OXC` pipeline.                                                                     |
| NPM Module        | `Configuration/Source/NPM/Index.ts`      | The package's `main`: `run()` and `getVersion()` over the platform binary.                                                                                                                         |
| NPM CLI           | `Configuration/Source/Bin/Rest.ts`       | The `Rest` command wrapper: locates the binary beside itself and passes the exit status through.                                                                                                   |
| Package Script    | `Configuration/Source/prepublishOnly.sh` | Compiles `NPM` and `Bin` with Rest itself into `Target/NPM` and `Target/Bin`.                                                                                                                      |
| Release Script    | `prepublishOnly.sh`                      | Builds the release binary for the detected target triple and copies it to `bin/`.                                                                                                                  |
| Postinstall       | `postinstall.js`                         | Detects platform/architecture and resolves `@codeeditorland/rest-<platform>-<arch>`.                                                                                                               |
| Model Projections | `Model/*.md`                             | `Changes`, `Channels`, `Commands`, `Conditions`, `Explore`, `ExtensionPoints`, `Extensions`, `Keybindings`, `Menus`, `Proxies`, `Receipts`, `Requirement`, `Schemas`, `Services`, `Workarounds`.   |
| Test Suites       | `Test/*.rs`                              | One integration suite per concern (compile, watch, server, facts, substitute, rewrite, style, NLS, worker, policy, plan, receipt, ...).                                                            |

---

## Project Structure 🗺️

```text
Element/Rest/
├── Configuration/
│   ├── Build.rs                 # Version bake + build-time TS compile (Inline/Runtime, Rewrite/Program)
│   └── Source/                  # Crate root, model, operations and CLI
│       ├── Library.rs           # Module index and Rest::* re-exports
│       ├── Main.rs              # Binary entry point
│       ├── Template.rs          # Local R lexeme
│       ├── CLI.rs               # CLI surface and dispatch
│       │   ├── Command.rs       # The one clap surface
│       │   ├── Dispatch.rs      # The branch over the verbs
│       │   ├── Options.rs       # Walk options
│       │   ├── Entry.rs / Walk.rs / Sequential.rs / Parallel.rs
│       │   ├── Summary.rs
│       │   └── Dispatch/        # Per-verb modules (Compile, Watch, Server, Artifact, Fact, Model, Reach, Explore, ...)
│       ├── Compiler.rs          # OXC compiler: parse → transform → generate
│       │   ├── Parse.rs / Transform.rs / Generate.rs / Emit.rs
│       │   ├── Run.rs / Run/    # Walk, driver, one, summary, failure, diagnostic
│       │   ├── Watch.rs / Watch/ # Actual, delivery, loop, rebuild
│       │   ├── Metric.rs / Write.rs
│       ├── Configuration.rs     # Typed option shapes
│       │   └── Compile / Compiler / Parse / Transform / Generate / Bundle / NLS / Worker / Profile / Effective / ModuleFormat
│       ├── Bundle.rs            # Builder, Entry, Manifest, Mode, Outcome, Rolldown, Workbench
│       ├── Server.rs            # Staged server build and ordered phases
│       │   └── Staging / File / Dependency / Carry / Stylesheet / Generated / Map
│       ├── Style.rs             # lightningcss provider (Compile, Bundle)
│       ├── NLS.rs               # Entry, Extract, Replace, Bundle, Generate, Metadata
│       ├── Worker.rs            # Bootstrap, Detect, Info, Kind
│       ├── Rewrite.rs           # Loader, Worker, Icon, OutputFolder
│       │   └── Program/        # Boot and Checkpoint TS sources (build-time compiled)
│       ├── Substitute.rs        # Contract, Select, Infer, Type, Materialize
│       ├── Apply.rs / Realize.rs
│       ├── Artifact.rs          # Place, Copy, Inline, Realise, Server
│       ├── Configure.rs         # EditContext, Terminal
│       ├── Expose.rs / Patch.rs / Inject.rs / Insert.rs / Replace.rs / Strip.rs
│       ├── Extension.rs         # Catalog, Packages
│       ├── Fact.rs              # Scan, Kinds, Channels, Commands, Services, Events, VSCodeSchema, ...
│       ├── Schema.rs            # VS Code schema parser (API, Inventory, Protocol, Types, Unified, Fixture)
│       ├── Model.rs             # Projection emit
│       ├── Plan.rs / Policy.rs / Receipt.rs
│       ├── Reach.rs / Explore.rs
│       ├── Layout.rs            # Default, Land
│       ├── Flavor.rs / Build.rs / Land.rs
│       ├── Inline/Runtime.rs    # decorate, decorateParam, decorateMetadata, usingCtx (build-time compiled)
│       ├── NPM/Index.ts         # Package main (compiled by Rest)
│       ├── Bin/Rest.ts          # CLI wrapper (compiled by Rest)
│       └── prepublishOnly.sh    # Compiles NPM and Bin into Target/
├── Model/                       # Generated projections (Changes, Channels, Commands, ...)
├── Test/                        # One integration suite per concern
├── Documentation/
│   ├── GitHub/                  # Architecture, DeepDive
│   └── Rust/                    # Cargo doc output
├── bin/                         # Release binary + Rest.js wrapper
├── index.js                     # Legacy package entry (Target/NPM/Index.js is the main)
├── postinstall.js               # Platform/arch detection and binary resolution
├── prepublishOnly.sh            # Release build for the target triple
├── package.json                 # @codeeditorland/rest
├── Cargo.toml
└── README.md
```

---

## In the Land Project 🔌

**Rest** is the build-time compiler and server builder of the **Land** Code
Editor. It reads the vendored `VS Code` tree, compiles the modules **Cocoon**
loads and the server tree **SideCarServe** launches, and hands **Sky** the
`workbench.js` bundle it mounts in the `Tauri` WebView. **Maintain**
orchestrates the build; **Water** uses Rest as a library to compile probe
`TypeScript` at build time.

### Integration 🔗

| Consumer        | How Rest Is Used                                                                                                           |
| --------------- | -------------------------------------------------------------------------------------------------------------------------- |
| **Maintain** 💪🏻 | Invokes the `Rest` CLI/binary as part of the Land build; profiles set `Product`, `Variant`, `Pack` and `Boot`.             |
| **Cocoon** 🦋   | Loads (`require()`s) the compiled `JavaScript` tree Rest produced.                                                         |
| **Sky** 🌌      | Depends on `@codeeditorland/rest` and bundles `workbench.js` / `workbench.web.main.js` from `Target/Microsoft/VSCode`.     |
| **Mountain** ⛰️ | Runs the compiled server tree and desktop shell; consumes the published tree digest from `Target/Store`.                   |
| **SideCar** 🚃  | `SideCarServe` resolves the vendored `Node.js` and runs `serve.js` from the tree `Rest Server` produced.                   |
| **Water** 💧    | Compiles probe and script `.ts` with Rest as a library (`Compile::Probe!`) and builds or reuses the server in the harness. |
| **Common** 🧩   | Shared type definitions, telemetry and utility functions used across the Land `Rust` infrastructure.                       |

---

## Getting Started 🚀

### Prerequisites 📦

- **`Rust`** 1.95.0 or later (edition 2024)
- No external bundler on `PATH`: the build script compiles `Inline/Runtime` and
  `Rewrite/Program` `TypeScript` with the in-process `OXC` pipeline, and
  workbench bundling uses the `rolldown` crate.
- **`Node.js`** 24 or later and **npm** for the `@codeeditorland/rest` package
- A `VS Code` checkout at `Dependency/Microsoft/Dependency/Editor` for `server`,
  `facts`, `model`, `reach` and `explore`

### Build 📦

```bash
cd Element/Rest
cargo build --release

# Debug binary used by Maintain's debug profiles
cargo build
```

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

# land: compile Land's own Element TypeScript with this compiler
Rest Land

# reach: report how much of the tree the entries reach
Rest Reach

# explore: generative exploration of the pinned source
Rest Explore

# model: re-emit the Element's Model projections from the store
Rest Model

# facts: derive the source facts into the store
Rest Facts

# server: compile the VS Code server tree, publish the artefact, derive facts, refresh the model
Product=Server Rest Server

# artifact: place the server tree, or a candidate set from a JSON config
Rest Artifact
Rest Artifact --Config placement.json
```

A bare `Rest` runs `Walk` with its defaults (`.`, `.ts`, `node_modules`,
sequential). `Product` selects the flavour: `Server` (default), `Static`,
`ExtensionHost`, `ExtensionHostWorker`, `Desktop` or `IPC`.

### NPM Package 📦

```bash
# Install the package (resolves the platform binary as an optional dependency)
npm install @codeeditorland/rest

# Run the CLI wrapper
npx Rest --help
```

`postinstall.js` reads `process.platform` and `process.arch` and resolves
`@codeeditorland/rest-darwin-arm64`, `@codeeditorland/rest-darwin-x64`,
`@codeeditorland/rest-linux-x64` or `@codeeditorland/rest-win32-x64`. Set
`REST_SKIP_INSTALL=true` to skip the lookup.
`Configuration/Source/prepublishOnly.sh` compiles the package's own `TypeScript`
with Rest itself (`REST_BINARY_PATH`, the workspace target directory, then
`Rest` on `PATH`); `prepublishOnly.sh` builds the release binary for the
detected target triple and copies it to `bin/`.

### As a Library 📦

```toml
[dependencies]
Rest = { git = "https://github.com/CodeEditorLand/Rest.git", branch = "Current" }
```

```rust
use Rest::{Compiler, Configuration};

// One file from source text to JavaScript, through parse, transform and generate.
let Compiler = Compiler::Lifecycle::Fn::Fn(Configuration::Request::Compiler::Struct::default());
let Output = Compiler.Compile("src/entry.ts", Source, Path::new("out/entry.js"))?;
```

### Key Dependencies 🧩

| Crate                                                                           | Purpose                                                                |
| ------------------------------------------------------------------------------- | ---------------------------------------------------------------------- |
| `oxc_allocator`, `oxc_parser`, `oxc_transformer`, `oxc_codegen`, `oxc_semantic` | The `TypeScript`/`JavaScript` compiler pipeline                        |
| `oxc_ast`, `oxc_ast_visit`, `oxc_span`, `oxc_syntax`                            | AST types, visitors and spans                                          |
| `lightningcss`                                                                  | Stylesheet parse, transform and print                                  |
| `rayon`                                                                         | Parallel compilation across CPU cores                                  |
| `tokio`                                                                         | Async runtime for the CLI and the server build                         |
| `clap`                                                                          | CLI argument parsing                                                   |
| `notify`                                                                        | File-system watch notifications                                        |
| `walkdir`, `globset`, `regex`                                                   | Source discovery and include/exclude matching                          |
| `futures`                                                                       | Async streams                                                          |
| `serde`, `serde_json`, `toml`                                                   | Option, manifest and fact serialization                                |
| `anyhow`, `tracing`, `tracing-subscriber`                                       | Error reporting and diagnostics                                        |
| `bbtree`, `Store`                                                               | Workspace store for facts, projections and receipts                    |
| `Connective`, `Composite`, `Lexeme`, `Common`                                   | Workspace substrates, assembly, lexemes and shared types               |
| `Console` (optional, `Console` feature)                                         | Internal development/research console; never enabled by product builds |

---

## Security 🔒

`Rest` enforces security at multiple layers:

| Layer                     | Mechanism                                                                                                                                                                                                |
| ------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Type safety**           | `Rust`'s compile-time type system validates all configuration and CLI-argument schemas through `Configuration/` and `CLI/` - malformed input is rejected before reaching build logic                     |
| **Memory safety**         | `Rust`'s ownership semantics eliminate buffer overflows, use-after-free, and data races without a garbage collector                                                                                      |
| **Input validation**      | Structured deserialization via `serde` and `clap` validates all configuration inputs and CLI arguments at the boundary                                                                                   |
| **Trust-boundary policy** | `Policy::Review::Fn` classifies operations that weaken a trust boundary and `Policy::Permit::Fn` requires a grant before one is realised - a migration cannot carry a downgrade forward as an ordinary transform |
| **Digest proof**          | `Receipt::Satisfied` answers whether the text in hand is the realisation of a payload by digest, not by a marker comment someone can copy                                                                |
| **Atomic product swap**   | The server build writes to a staging sibling and swaps the previous tree aside, so an interrupted build cannot leave a half-written product in place                                                     |
| **Compiler sandboxing**   | The `OXC`-backed pipeline operates on in-memory ASTs - no file-system access beyond the explicitly configured input/output roots                                                                         |

---

## Compatibility 🔌

`Rest` is designed to be compatible with:

| Target                     | Integration                                                                  |
| -------------------------- | ---------------------------------------------------------------------------- |
| **`Maintain`** 💪🏻          | Invoked as a CLI/build step for compilation and build operations             |
| **`Dependency/Editor`** 💻 | Reads VS Code `TypeScript`/`JavaScript` source and extensions as build input |
| **`Cocoon`** 🦋            | Loads the compiled `JavaScript` tree Rest produced                           |
| **`Sky`** 🌌               | Resolves the product tree through the `@codeeditorland/rest` package         |
| **`Mountain`** ⛰️          | Runs the server tree and consumes the published digest and facts             |
| **`SideCar`** 🚃           | `SideCarServe` launches `serve.js` from the server tree Rest produced        |
| **`Water`** 💧             | Compiles probe `TypeScript` with Rest as a library (`Compile::Probe!`)       |
| **`Common`** 🧩            | Shared trait implementations, telemetry and type definitions                 |

---

## API Reference 📖

- **[`Rust` API Documentation](https://rust.documentation.rest.editor.land/)**
- **[`@codeeditorland/rest`](https://www.npmjs.com/package/@codeeditorland/rest)** -
  package entry (`run`, `getVersion`) and the `Rest` CLI wrapper
- [Model Projections](https://github.com/CodeEditorLand/Rest/tree/Current/Model/) -
  `Commands.md`, `Channels.md`, `Services.md`, `Schemas.md`, `Receipts.md` and
  the rest of the Element's generated projections
- [Documentation/GitHub](https://github.com/CodeEditorLand/Rest/tree/Current/Documentation/GitHub/) -
  architecture and deep-dive notes

---

## Related Documentation 📖

- [Architecture Overview](https://Editor.Land/Doc/architecture) - Land system
  architecture
- [Why `Rust`](https://Editor.Land/Doc/why-rust) - Why `Rust` for Land
  infrastructure
- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md) -
  complete documentation index
- [CHANGELOG](https://github.com/CodeEditorLand/Rest/tree/Current/CHANGELOG.md) -
  version history
- **Water** 💧 - Splash repository and probe -
  [GitHub](https://github.com/CodeEditorLand/Water)
- **Maintain** 💪🏻 - build system and development runner -
  [GitHub](https://github.com/CodeEditorLand/Maintain)
- **Mountain** ⛰️ - main application process -
  [GitHub](https://github.com/CodeEditorLand/Mountain)
- **Cocoon** 🦋 - extension host -
  [GitHub](https://github.com/CodeEditorLand/Cocoon)
- **Sky** 🌌 - workbench UI layer -
  [GitHub](https://github.com/CodeEditorLand/Sky)
- **SideCar** 🚃 - prebuilt Node sidecar -
  [GitHub](https://github.com/CodeEditorLand/SideCar)
- **Common** 🧩 - shared abstract foundation -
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

**Land** 🏞️ is proud to be an open-source endeavor. Our journey is significantly
supported by the organizations and projects that believe in the future of
open-source software.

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

**Project Maintainers**: Source Open
([Source/Open@editor.land](mailto:Source/Open@editor.land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Rest) |
[Report an Issue](https://github.com/CodeEditorLand/Rest/issues) |
[Security Policy](https://github.com/CodeEditorLand/Rest/security/policy)
