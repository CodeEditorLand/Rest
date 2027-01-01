<table>
	<tr>
		<td colspan="1">
			<h3 align="center">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://editor.land/Dark/Image/GitHub/Land.svg" />
					<source media="(prefers-color-scheme: light)" srcset="https://editor.land/Image/GitHub/Land.svg" />
					<img width="28" alt="Land Logo" src="https://editor.land/Image/GitHub/Land.svg" />
				</picture>
			</h3>
		</td>
		<td colspan="3" valign="top">
			<h3 align="center">
				Rest
			</h3>
		</td>
	</tr>
</table>

---

# [**Rest**][Rest] ⛱️ Architecture

[`Rest`][Rest] ⛱️ is the JavaScript and TypeScript compiler and output-transform
engine of the [**Land**][Land] 🏞️ Code Editor. It compiles the pinned VS Code
tree with an `OXC` pipeline, rewrites the compiled modules so they resolve under
Land, bundles the workbench for the [`Sky`][Sky] 🌌 shell, and owns the compiled
VS Code tree in `Target/Microsoft/VSCode`. [`Maintain`][Maintain] 💪🏻 drives the
Element (`Rest Compile`, `Rest Server`, `Rest WorkbenchBundle`); [`Sky`][Sky] 🌌
consumes the package `@codeeditorland/rest` and the `land.rest.bundle.v1`
manifest.

- Compiles, transforms, and generates JavaScript in one allocator scope
- Rewrites the compiled tree for the Land runtime (stylesheets, polyfills,
  service substitutions, worker URLs, telemetry endpoints, extension manifests)
- Bundles the workbench into the [`Rest`][Rest] ⛱️–[`Sky`][Sky] 🌌 bundle
  protocol
- Provides the `FileProtocol` rewrite that routes `vscode-file://`,
  `vscode-userdata://`, `vscode-resource://`, and `vscode-remote://` reads and
  writes through [`Mountain`][Mountain] ⛰️'s `file:read` / `file:write` and
  `extensions:get`

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Architecture](#architecture)
3. [Compilation Pipeline](#compilation-pipeline)
4. [Configuration](#configuration)
5. [CLI Usage](#cli-usage)
6. [Integration Points](#integration-points)
7. [Performance](#performance)
8. [Shim Compatibility](#shim-compatibility)
9. [Related Documentation](#related-documentation)

---

## Overview 📋

```mermaid
graph TB
    subgraph Rest["Rest - OXC compiler and tree builder"]
        CLI["CLI/Parser + CLI/Run<br/>verb surface"]
        COMP["Compiler/Stage<br/>Parse -> Transform -> Generate"]
        BUNDLE["Bundle/ + Bundler/<br/>Rolldown workbench bundle"]
        SERVER["Server/<br/>compiled VS Code tree"]
        REWRITE["Rewrite/ + Substitute/ + Apply/<br/>tree rewrites"]
        POLY["Rewrite/Polyfill/<br/>FileProtocol / Telemetry / IPCRenderer / Process"]
    end

    TS["TypeScript sources<br/>(.ts / .tsx / .mts / .cts)"] --> CLI
    CLI --> COMP
    CLI --> BUNDLE
    CLI --> SERVER
    COMP --> JS["JavaScript modules<br/>(.js)"]
    SERVER --> TREE["Target/Microsoft/VSCode<br/>out/ + extensions/ + node_modules/"]
    REWRITE --> TREE
    POLY --> TREE
    BUNDLE --> MANIFEST["land.rest.bundle.v1<br/>manifest.json"]
```

- [`Rest`][Rest] ⛱️ is a `Rust` binary and library that provides a
  `TypeScript`-to-`JavaScript` compiler using the `OXC` toolchain.
    - Handles decorators, class-field transformations, JSX, and `TypeScript`
      type stripping
    - Produces output compatible with VS Code's module system
    - Produces the compiled tree consumed by [`Maintain`][Maintain] 💪🏻,
      [`Cocoon`][Cocoon] 🦋 and [`Sky`][Sky] 🌌
    - Applies the rewrite, substitution, and fold passes that make the compiled
      tree run under Land

| Attribute    | Value                                                                                                                                                                                                                        |
| ------------ | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Language     | `Rust` (edition 2024)                                                                                                                                                                                                        |
| Crate type   | Binary + library (`rlib`; library `LibraryRest`, binary [`Rest`][Rest] ⛱️)                                                                                                                                                   |
| `OXC`        | `oxc_parser`, `oxc_semantic`, `oxc_transformer`, `oxc_codegen`, `oxc_ast`, `oxc_span`, `oxc_syntax` `0.163.0`                                                                                                                |
| Bundler      | `rolldown` (workspace path)                                                                                                                                                                                                  |
| Stylesheets  | `lightningcss`                                                                                                                                                                                                               |
| Dependencies | [`Common`][Common] 🧑🏻‍🏭, `Composite`, `Compositional`, `Hosted`, `Lexeme`, `Operational`, `Projective`, `Store`, `Style`, `Syntactic`, `clap`, `rayon`, `notify`, `globset`, `sha2`, `serde_json`, `tsrs_core`, `tsrs_execute` |
| Consumed by  | [`Maintain`][Maintain] 💪🏻 (build driver), [`Cocoon`][Cocoon] 🦋 (extension host), [`Sky`][Sky] 🌌 (`@codeeditorland/rest`)                                                                                                   |
| Features     | Default empty; optional `Console`, `RestReactorBuild`, `TestStage`, `FactScanCacheTest`                                                                                                                                      |

---

## Architecture 🏗️

[`Rest`][Rest] ⛱️ keeps its crate under `Configuration/Source/`. The binary
entry parses the verb surface and dispatches to the module that owns the work;
the library root declares the same module tree for embedders and tests.

```mermaid
graph TB
    BIN["Configuration/Source/Main.rs<br/>binary entry"] --> CLI["Configuration/Source/CLI/<br/>parser, walk, dispatch"]
    LIB["Configuration/Source/Library.rs<br/>library root"] --> CLI
    CLI --> COMP["Configuration/Source/Compiler/<br/>OXC pipeline"]
    CLI --> BUNDLE["Configuration/Source/Bundle/<br/>workbench bundle"]
    CLI --> SERVER["Configuration/Source/Server/<br/>tree build"]
    CLI --> APPLY["Configuration/Source/Apply/<br/>contract and fold application"]
    COMP --> STAGE["Compiler/Stage/<br/>Parse -> Transform -> Generate"]
    SERVER --> REWRITE["Configuration/Source/Rewrite/<br/>tree rewrites"]
    SERVER --> SUBST["Configuration/Source/Substitute/<br/>provider substitution"]
    SERVER --> EXT["Configuration/Source/Extension/<br/>extension manifest + compile"]
    SERVER --> LAYOUT["Configuration/Source/Layout/<br/>path facts"]
```

```text
+---------------------------------------------------------+
|                       Rest                              |
|                                                         |
|  +------------------+  +------------------+             |
|  | CLI/             |  | Compiler/Stage/  |             |
|  | Parser + Run     |  | Parse            |             |
|  | Walk / Compile   |  | Transform        |             |
|  | Server / Bundle  |  | Generate         |             |
|  +------------------+  +------------------+             |
|                                                         |
|  +------------------+  +------------------+             |
|  | Bundle/          |  | Server/          |             |
|  | Manifest         |  | Run + Staging    |             |
|  | Workbench        |  | Product + Polyfill|            |
|  +------------------+  +------------------+             |
|                                                         |
|  +------------------+  +------------------+             |
|  | Rewrite/         |  | Substitute/      |             |
|  | Shapes + Polyfill|  | Contract + Install|            |
|  | Pass + Resource  |  | Materialize      |             |
|  +------------------+  +------------------+             |
+---------------------------------------------------------+
```

### Module Map 🗺️

| Path                                                                                                                                          | Purpose                                                                                                                                                                                                                                   |
| --------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Main.rs`                                                                                                                | Binary entry point; registers reducers, initializes OTLP telemetry, parses and dispatches the CLI                                                                                                                                         |
| `Configuration/Source/Library.rs`                                                                                                             | Library root (`LibraryRest`) and module tree                                                                                                                                                                                              |
| `Configuration/Source/CLI/`                                                                                                                   | Parser tree, verb dispatch, and default walk (`Configuration/Source/CLI/Parser/Verb.rs`, `Configuration/Source/CLI/Run/Fn.rs`, `Configuration/Source/CLI/Path/`)                                                                          |
| `Configuration/Source/Compiler/`                                                                                                              | One-file OXC pipeline (`Configuration/Source/Compiler/Stage/Parse.rs`, `Configuration/Source/Compiler/Stage/Transform.rs`, `Configuration/Source/Compiler/Stage/Generate.rs`) and build lifecycle                                         |
| `Configuration/Source/Bundle/`                                                                                                                | Workbench bundle protocol (`Configuration/Source/Bundle/Manifest/`, `Configuration/Source/Bundle/Workbench/`, `Configuration/Source/Bundle/Rolldown/`)                                                                                    |
| `Configuration/Source/Bundler/`                                                                                                               | Rolldown wrapper and single-file transpile (`Configuration/Source/Bundler/Run.rs`, `Configuration/Source/Bundler/Build.rs`)                                                                                                               |
| `Configuration/Source/Rewrite/`                                                                                                               | Text rewrites, resource rewrites, and runtime payloads (`Configuration/Source/Rewrite/Shapes/`, `Configuration/Source/Rewrite/Polyfill/`, `Configuration/Source/Rewrite/Resource/`, `Configuration/Source/Rewrite/Pass/`)                 |
| `Configuration/Source/Server/`                                                                                                                | Compiled-tree build phases (`Configuration/Source/Server/Run/Fn.rs`, `Configuration/Source/Server/Staging/`, `Configuration/Source/Server/Product.rs`, `Configuration/Source/Server/Polyfill.rs`)                                         |
| `Configuration/Source/Apply/`                                                                                                                 | Applies contracts, defines, and fold rules to a tree                                                                                                                                                                                      |
| `Configuration/Source/Substitute/`                                                                                                            | Provider substitution contracts and installation (`Configuration/Source/Substitute/Contract/`, `Configuration/Source/Substitute/Install/`)                                                                                                |
| `Configuration/Source/Classify/`                                                                                                              | Extension, source type, and module-format classification                                                                                                                                                                                  |
| `Configuration/Source/Extension/`                                                                                                             | Built-in extension manifest derivation and compilation                                                                                                                                                                                    |
| `Configuration/Source/Worker/`                                                                                                                | Worker bootstrap wrapping (`Configuration/Source/Worker/Bootstrap.rs`, `Configuration/Source/Worker/Detect.rs`)                                                                                                                           |
| `Configuration/Source/Style/`                                                                                                                 | CSS compilation and bundling through `lightningcss`                                                                                                                                                                                       |
| `Configuration/Source/Configuration/`                                                                                                         | Typed compile, stage, and profile options                                                                                                                                                                                                 |
| `Configuration/Source/Layout/`                                                                                                                | Path facts (`Configuration/Source/Layout/Default/Fn.rs`, `Configuration/Source/Layout/Land.rs`)                                                                                                                                           |
| `Configuration/Source/NLS/`                                                                                                                   | Localization extraction, generation, and replacement                                                                                                                                                                                      |
| `Configuration/Source/Schema/`                                                                                                                | VS Code TypeScript schema extraction                                                                                                                                                                                                      |
| `Configuration/Source/Policy/`                                                                                                                | Authority for operations that weaken a trust boundary                                                                                                                                                                                     |
| `Configuration/Source/Boundary/`                                                                                                              | Product-plane boundary gate                                                                                                                                                                                                               |
| `Configuration/Source/Assembly.rs`                                                                                                            | Composite assembly: materials, requires, and provides                                                                                                                                                                                     |
| `Configuration/Source/NPM/Index.ts`                                                                                                           | npm entry point for `@codeeditorland/rest`                                                                                                                                                                                                |
| `Configuration/Source/Bin/Rest.ts`                                                                                                            | CLI wrapper that resolves and runs the platform [`Rest`][Rest] ⛱️ binary                                                                                                                                                                  |
| `Configuration/Source/prepublishOnly.sh`                                                                                                      | Compiles this package's TypeScript into `Target/` with [`Rest`][Rest] ⛱️                                                                                                                                                                  |
| `Configuration/Build.rs`                                                                                                                      | Build script: version bake, runtime and rewrite-program TypeScript                                                                                                                                                                        |
| `Configuration/Build/`                                                                                                                        | Build-script helpers (`Configuration/Build/Compile.rs`, `Configuration/Build/Runtime.rs`, `Configuration/Build/Scripts.rs`, `Configuration/Build/Walk.rs`, `Configuration/Build/Cache.rs`, `Configuration/Build/Emit_Gallery_Program.rs`) |
| `prepublishOnly.sh`                                                                                                                           | Builds the platform binary for npm publishing                                                                                                                                                                                             |
| `package.json`                                                                                                                                | Package manifest (`main`, `bin`, scripts)                                                                                                                                                                                                 |
| `Configuration/Source/Server/Gate/`                                                                                                           | Tree gates: `Product`, `Lean`, `Exclude`, `Needed_Sides`, and `Serve`                                                                                                                                                                     |
| `Configuration/Source/Server/Generated/`                                                                                                      | Generated tree outputs (`Agent_Host_Crypto.rs`, `Serialize_Data.rs`, `Tabbed.rs`)                                                                                                                                                         |
| `Configuration/Source/Server/Carry.rs`, `Server/Map.rs`, `Server/Stylesheet.rs`, `Server/Dependency.rs`                                       | Asset carry, source-map drop, stylesheet payloads, and runtime package resolution                                                                                                                                                         |
| `Configuration/Source/Rewrite/Program/`                                                                                                       | Runtime rewrite program TypeScript compiled into `OUT_DIR` and embedded by the build script                                                                                                                                               |
| `Configuration/Generated/ContributionLiveness.rs`                                                                                             | Generated contribution liveness table emitted by `Maintain ContributionGraph` for the opt-in `LAND_CONTRIBUTION_DCE` pass                                                                                                                 |
| `Configuration/Source/Flavor.rs`, `Flag.rs`                                                                                                   | `RestFlavor` closed set, `Product` refusal, and the `Flag!` boolean gate                                                                                                                                                                  |
| `Configuration/Source/Configure.rs`, `Disable.rs`, `Sequential.rs`                                                                            | Selected capability rows realised as inert contributions, options, and sequential loaders                                                                                                                                                 |
| `Configuration/Source/Declare.rs`, `Expose.rs`, `Modules.rs`, `Artifact.rs`, `Realize.rs`, `Receipt.rs`                                       | Declaration emission, workbench service accessor, package placement, artifact placement, realisation, and receipts                                                                                                                        |
| `Configuration/Source/Export.rs`, `Model.rs`, `Fact.rs`, `Reach.rs`, `Plan.rs`, `Projection.rs`, `Reducer.rs`, `Coordinate.rs`, `Identity.rs` | Export dialect, model projections, fact extraction, reachability, plans, Container projections, reducers, coordinates, and identities                                                                                                     |
| `Configuration/Source/Insert.rs`, `Replace.rs`, `StaticBlock.rs`, `Strip.rs`, `Hoist.rs`, `Mangle.rs`, `Define.rs`, `Transpile.rs`            | Exact rewrites and source transforms: anchors, literal replacement, static blocks, strips, hoisting, mangling, defines, and single-file transpile                                                                                         |
| `Configuration/Source/Prerequisite.rs`, `Exclude.rs`                                                                                          | Upstream-generated prerequisites and exclusion families                                                                                                                                                                                   |
| `Configuration/Source/Land.rs`, `Test.rs`                                                                                                     | `Land` verb compiler and the opt-in `TestStage` upstream test staging (`LandTestMode`)                                                                                                                                                    |
| `Test/`                                                                                                                                       | Integration and unit test targets                                                                                                                                                                                                         |

---

## Compilation Pipeline 🔬

```mermaid
graph TB
    TS["TypeScript input"] --> PARSE["Syntactic::TypeScript::Parse<br/>OXC Parser"]
    PARSE --> SEM["OXC Semantic<br/>enum evaluation + scoping"]
    SEM --> TRANS["OXC Transformer<br/>TS strip / decorators / class fields / JSX / target / module"]
    TRANS --> CODE["OXC Codegen<br/>comments / minify / source map"]
    CODE --> OUT["JavaScript output<br/>(.js) + optional .js.map"]
```

The `OXC` compilation pipeline processes `TypeScript` input in one allocator
scope:

1. **Parse (`Configuration/Source/Compiler/Stage/Parse.rs`)**
    - Parses through the shared `Syntactic::TypeScript::Parse` boundary with the
      source type from `Classify::SourceType::Fn`
    - Accepts `TypeScript` syntax, decorators, JSX, and modern ECMAScript
    - Reports parse diagnostics as `Parse errors: ...`
2. **Semantic (`Configuration/Source/Compiler/Stage/Transform.rs`)**
    - Builds semantics with enum evaluation so the transformer can lower enums
    - Resolves symbols and scopes for the transform pass
3. **Transform (`Configuration/Source/Compiler/Stage/Transform.rs`)**
    - Strips `TypeScript` types and lowers decorators and class fields
    - Applies JSX, target, and module options
    - Refuses `Amd` and `Umd` module formats, which OXC cannot emit
4. **Codegen (`Configuration/Source/Compiler/Stage/Generate.rs`)**
    - Emits JavaScript text with the configured comment and minify options
    - Writes a source map beside the module when `SourceMaps` is enabled
    - Refuses a `SourceMapName` that is not a plain file name

Input: `TypeScript` input (`.ts`, `.tsx`, `.mts`, `.cts`). Output: `JavaScript`
output (`.js`, `.cjs`, `.mjs`) and, when requested, a sibling `.js.map`.

### Parallel Processing ⚡

[`Rest`][Rest] ⛱️ compiles files in parallel with `rayon`:

- `Compile --Parallel` and `Walk --Parallel` fan out per-file builds
- The fan-out is resolved by `Hosted::Execution::Worker` for the Compiler
  workload: bounded by CPU parallelism and available memory, or by a positive
  `REST_WORKERS` override clamped to CPU parallelism
  (`Configuration/Source/CLI/Path/Parallel/Workers.rs`)
- Each entry is compiled with the default compiler options on the `Walk` path;
  `Compile` and `Watch` honour the shared compiler flags through
  `Configuration/Source/CLI/Run/Options.rs`

---

## Configuration ⚙️

```mermaid
graph LR
    CLI["CLI verb + flags"] --> CFG["Configuration/Request<br/>typed options"]
    ENV["Environment gates"] --> CFG
    CFG --> OUT["Output directory<br/>or compiled tree"]
```

[`Rest`][Rest] ⛱️ reads its options from the command surface
(`Configuration/Source/CLI/Parser/Verb.rs`) and from environment gates. Boolean
gates are true only when the variable is the literal `true`
(`Configuration/Source/Flag.rs`).

### Compiler Flags ⚙️

`Compile` and `Watch` share these flags through
`Configuration/Source/CLI/Run/Options.rs`:

| Verb               | Flag / Gate                 | Default                     | Description                                                                              |
| ------------------ | --------------------------- | --------------------------- | ---------------------------------------------------------------------------------------- |
| `Compile`, `Watch` | `-i`, `--Input`             | (required for `Compile`)    | Directory of TypeScript sources                                                          |
| `Compile`, `Watch` | `-o`, `--Output`            | (required for `Compile`)    | Output directory for compiled JavaScript                                                 |
| `Compile`, `Watch` | `--Target`                  | `esnext`                    | Target ECMAScript version                                                                |
| `Compile`, `Watch` | `--Module`                  | `esmodule`                  | Module format (`commonjs`, `esmodule`)                                                   |
| `Compile`, `Watch` | `--SourceMaps`              | `false`                     | Write `<file>.js.map` beside each module and append `//# sourceMappingURL=`              |
| `Compile`, `Watch` | `--UseDefineForClassFields` | `false`                     | `useDefineForClassFields` (VS Code: `false`)                                             |
| `Compile`, `Watch` | `--Minify`                  | `false`                     | Minify the generated JavaScript                                                          |
| `Compile`, `Watch` | `--Mangle`                  | `false`                     | Rename `#private` class members to short names                                           |
| `Compile`, `Watch` | `--StripComments`           | `false`                     | Drop comments from the generated JavaScript                                              |
| `Compile`, `Watch` | `--Generated`               | `false`                     | Format and provenance-stamp emitted modules as generated output                          |
| `Compile`          | `-P`, `--Parallel`          | off                         | Compile in parallel                                                                      |
| `Compile`          | `-E`, `--Exclude`           | `node_modules,.d.ts`        | Comma-separated path fragments to skip                                                   |
| `Compile`          | `--Define`                  | none                        | Compile-time global defines (`KEY=VALUE`, repeatable)                                    |
| `Compile`          | `--DefineFile`              | none                        | File of compile-time defines, one `KEY=VALUE` per line                                   |
| `Watch`            | `--Live`                    | off                         | Watch the whole Land workspace, re-run affected tasks, recompile [`Sky`][Sky] 🌌, reload |
| `Watch`            | `--Port`                    | `LiveReloadPort` or `35729` | Port of the live-reload endpoint                                                         |
| `Watch`            | `--Variant`                 | none                        | [`Sky`][Sky] 🌌 shell variant the live loop builds                                       |

### Walk Flags 🚶

| Verb   | Flag               | Default        | Description                                    |
| ------ | ------------------ | -------------- | ---------------------------------------------- |
| `Walk` | `-R`, `--Root`     | `.`            | Directory the walk starts from                 |
| `Walk` | `--Pattern`        | `.ts`          | Suffix (or glob) an entry must carry           |
| `Walk` | `-E`, `--Exclude`  | `node_modules` | Comma-separated path fragments the walk skips  |
| `Walk` | `-P`, `--Parallel` | off            | Build the entries in parallel                  |
| `Walk` | `-o`, `--Output`   | `Target/Walk`  | Output directory for compiled JavaScript files |

### Bundle Flags 📦

| Verb              | Flag              | Default                    | Description                                                       |
| ----------------- | ----------------- | -------------------------- | ----------------------------------------------------------------- |
| `Bundle`          | `-e`, `--Entry`   | (required)                 | Entry module to bundle                                            |
| `Bundle`          | `-o`, `--Out`     | (required)                 | Output file                                                       |
| `Bundle`          | `--Format`        | `esm`                      | Output format (`esm`, `cjs`, `iife`, `umd`)                       |
| `Bundle`          | `--Platform`      | `node`                     | Target platform (`node`, `browser`, `neutral`)                    |
| `Bundle`          | `--Minify`        | `false`                    | Minify the output                                                 |
| `Bundle`          | `--SourceMaps`    | `false`                    | Emit a source map                                                 |
| `Bundle`          | `--External`      | none                       | Modules never bundled (`pattern`; `prefix*` wildcard; repeatable) |
| `Bundle`          | `--Define`        | none                       | Compile-time defines (`KEY=VALUE`, repeatable)                    |
| `Bundle`          | `--DefineFile`    | none                       | File of compile-time defines, one `KEY=VALUE` per line            |
| `Bundle`          | `--Alias`         | none                       | Alias `specifier=replacement` (repeatable)                        |
| `Bundle`          | `--Banner`        | none                       | Banner text prepended to the bundle                               |
| `Bundle`          | `--KeepNames`     | `false`                    | Keep function names when minifying                                |
| `WorkbenchBundle` | `-r`, `--Request` | `LAND_REST_BUNDLE_REQUEST` | Path to a `land.rest.bundle.request.v1` JSON request              |
| `WorkbenchBundle` | `-o`, `--Out`     | request's `outDir`         | Bundle output directory                                           |

### Tree Gates 🌲

`Rest Server` reads these gates through `Configuration/Source/Server/Run/Fn.rs`
and `Configuration/Source/Server/Gate/Product.rs`:

| Gate                    | Default  | Description                                                                                                                                      |
| ----------------------- | -------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `Product`               | `Server` | Product flavour: `Server`, `Static`, `ExtensionHost`, `ExtensionHostWorker`, `Desktop`, `IPC` (aliases `Web`, `Extension`, `Worker`, `Electron`) |
| `Clean`                 | `false`  | Rebuild the staging tree from nothing instead of copying the previous tree                                                                       |
| `Disable`               | `false`  | Ambient: payloads and downstream transforms skipped (vanilla tree)                                                                               |
| `DisableUIFixes`        | `false`  | Skip only the CSS/compositor/eager UI payloads; wire payloads still run                                                                          |
| `SourceMaps`            | `false`  | Write a `.map` beside each module and the comment that points at it                                                                              |
| `Minify`                | `false`  | Trim whitespace in the emitted JavaScript                                                                                                        |
| `StripComments`         | `false`  | Drop the preserved comments                                                                                                                      |
| `Mangle`                | `false`  | Rename `#private` class members to short names                                                                                                   |
| `Lean`                  | none     | Comma-separated named deltas that drop runtime packages from placement                                                                           |
| `ProductFlavor`         | none     | Active variant that scopes the store's fold rules                                                                                                |
| `LandTestMode`          | off      | Stage upstream test roots; requires a Rest binary built with the `TestStage` Cargo feature                                                       |
| `LAND_CONTRIBUTION_DCE` | unset    | Opt-in contribution liveness pass that disables provably unimported workbench modules                                                            |
| `REST_WORKERS`          | adaptive | Explicit cap for the memory-aware walk/compile fan-out, clamped to CPU parallelism                                                               |

### Output Configuration ⚙️

```sh
Rest Compile --Input src --Output lib --Target esnext --SourceMaps
```

---

## CLI Usage 💻

```mermaid
graph LR
    ENTRY["Rest <Verb>"] --> VERBS["Walk / Compile / Bundle / WorkbenchBundle<br/>Watch / Land / Reach / Explore / Model / Fact<br/>History / Server / Artifact / Provider / Completions"]
    VERBS --> OPTS["--Input / --Output / --Target / --Module<br/>--SourceMaps / --Minify / --Mangle<br/>--Parallel / --Exclude / --Define"]
```

`Rest --help` prints the verb surface. An absent verb dispatches the default
`Walk` over `.` for `.ts` entries into `Target/Walk`.

`Rest Completions --Shell bash|zsh|powershell` prints a shell completion script
generated from the typed `CLI::Parser::Registry` (flags, defaults, aliases and
closed value sets). The same rows are compared against the clap command tree and
the prepublish script in the registry tests.

```sh
# Single-root compilation
Rest Compile --Input src/index.ts --Output dist/

# Directory compilation (parallel)
Rest Compile --Input src/ --Output dist/ --Parallel

# With source maps
Rest Compile --Input src/index.ts --Output dist/ --SourceMaps

# Default walk over the tree
Rest Walk --Root . --Pattern .ts --Output Target/Walk

# Bundle one entry
Rest Bundle --Entry src/index.ts --Out dist/index.js --Format esm --Platform browser

# Build the compiled VS Code tree
Rest Server

# Bundle the workbench for the Rest-Sky protocol
Rest WorkbenchBundle --Request request.json --Out Target/Bundle

# Print the provider-owned build defines as shell exports
Rest Provider

# Replay one file's revisions over the pinned Editor's git history
Rest History src/vs/code/electron-main/app.ts --JSON
```

---

## Integration Points 🔌

```mermaid
sequenceDiagram
    participant MAINTAIN as Maintain
    participant REST as Rest
    participant TREE as Target/Microsoft/VSCode
    participant SKY as Sky
    participant COCOON as Cocoon

    MAINTAIN->>REST: Rest Server
    REST->>TREE: compile + rewrite + place + swap
    MAINTAIN->>REST: Rest WorkbenchBundle --Request
    REST-->>MAINTAIN: land.rest.bundle.v1 manifest.json
    SKY->>REST: @codeeditorland/rest (bundle protocol)
    SKY->>TREE: load compiled workbench modules
    COCOON->>TREE: load compiled extension host modules
```

- [**`Maintain`**][Maintain] 💪🏻 drives [`Rest`][Rest] ⛱️ through the CLI:
  `Rest Server` builds the compiled tree, `Rest WorkbenchBundle` produces the
  [`Rest`][Rest] ⛱️–[`Sky`][Sky] 🌌 bundle, and `Rest Compile` is the general
  compiler verb the Element scripts and [`Maintain`][Maintain] 💪🏻 call.
  [`Maintain`][Maintain] 💪🏻 owns the build/update/format CLI; [`Rest`][Rest] ⛱️
  keeps its own build scripts (`prepublishOnly.sh` and
  `Configuration/Source/prepublishOnly.sh`).
- [**`Sky`**][Sky] 🌌 consumes the compiled tree through the package
  `@codeeditorland/rest` and the `land.rest.bundle.v1` manifest. [`Sky`][Sky] 🌌
  loads the workbench from [`Rest`][Rest] ⛱️'s compiled package, not a separate
  compiled-tree Element.
- [**`Cocoon`**][Cocoon] 🦋 loads the JavaScript produced by [`Rest`][Rest] ⛱️
  from `Target/Microsoft/VSCode/out` and the compiled extensions.
- [**`Mountain`**][Mountain] ⛰️ supplies the runtime RPCs the rewritten tree
  calls: `FileProtocol` routes `vscode-file://` and `vscode-userdata://` reads
  and writes through `file:read` / `file:write`, resolves `vscode-resource://`
  authorities through `extensions:get` and then `file:read`, and serves
  `vscode-remote://` only for local authorities.
- **`Target/Microsoft/VSCode`** is the compiled VS Code tree [`Rest`][Rest] ⛱️
  owns: `Target/Microsoft/VSCode/out/` holds the compiled modules,
  `Target/Microsoft/VSCode/extensions/` the built-in extensions, and
  `Target/Microsoft/VSCode/node_modules/` the placed runtime packages.
  [`Rest`][Rest] ⛱️ omits `vsda` from the placed runtime and the server accepts
  the unsigned WebSocket handshake.
- **`land.rest.bundle.v1`** is the directory contract for a workbench bundle:
  the manifest declares the build identity, variant, entry, every bundle file
  with its byte length and SHA-256, the runtime roots (`vscodeFileRoot`,
  `workerBase`, `nls`, `product`), and the input digests. The bundle is written
  into a staging directory and published atomically with its manifest written
  last.

---

## Performance ⚡

[`Rest`][Rest] ⛱️ is built around five execution choices:

| Mechanism                                 | Effect                                                                          |
| ----------------------------------------- | ------------------------------------------------------------------------------- |
| One allocator scope per file              | Parse, transform, and codegen share one AST lifetime with no escape             |
| `rayon` fan-out with a bounded worker set | Parallel compilation across files via the memory-aware Hosted worker budget     |
| Single-pass `OXC` pipeline                | Type stripping, decorators, class fields, JSX, and codegen run in-process       |
| `rolldown` bundling                       | One bundling call per workbench request                                         |
| Staged tree swap                          | All tree phases write to a staging root; the live tree changes only at the swap |

The `Walk` path compiles each entry with the default compiler options; `Compile`
and `Watch` accept the explicit flags. `Server` runs its phases in order on one
thread and reports each phase's elapsed time.

---

## Shim Compatibility 🧩

```mermaid
graph TB
    SHIM["TierShim env var"] --> LOW["TierShim=Own/Preempt<br/>prototype hooks"]
    SHIM --> COV["TierShim=Proxy/Replace<br/>service routing + audit"]
    LOW --> ENG["VS Code engine events"]
    COV --> ENG
```

| 🟠 Low-Level Shim                              | 🔵 Coverage Shim                   |
| ---------------------------------------------- | ---------------------------------- |
| Tier: `TierShim=Own\|Preempt`                  | Tier: `TierShim=Proxy\|Replace`    |
| Engine prototype hooks                         | Service routing + audit            |
| Error, Emitter, Cancel, Dispose, Async, Timing | IPC SwallowMap, DI proxy, AuditLog |

> This Element supports the Land deep-shim interception system. The shim
> intercepts VS Code engine events at both the JavaScript prototype level
> (orange) and the application service level (blue). Gated behind `TierShim` env
> var (default: `None` - zero overhead). See the [Shim documentation][Shim].

**Shim Modules:** No shim-specific modules - events routed through
[`Wind`][Wind] 🍃/[`Mountain`][Mountain] ⛰️/[`Cocoon`][Cocoon] 🦋.

---

## Related Documentation 📖

```mermaid
graph LR
    DOCS["Related documentation"] --> LINKS["DeepDive / README / Land build docs"]
```

- [Rest DeepDive][DeepDive] - module-by-module walkthrough and data flow
- [Rest README][README] - index, current shape, source map, and boundaries
- [BuildPipeline][BuildPipeline] - build pipeline integration
- [RestSkyBundleProtocol][RestSkyBundleProtocol] - `land.rest.bundle.request.v1`
  / `land.rest.bundle.v1` contract
- [RustInfrastructure][RustInfrastructure] - `Rust` backend components
- [Building][Building] - build commands and the single-Variant build model
- [Land Architecture][LandArchitecture] - system architecture

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Rest) |
[Report an Issue](https://github.com/CodeEditorLand/Rest/issues)

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[BuildPipeline]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[Building]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Building.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[DeepDive]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/DeepDive.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Land]: https://github.com/CodeEditorLand/Land
[LandArchitecture]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Architecture.md
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[README]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[RestSkyBundleProtocol]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RestSkyBundleProtocol.md
[RustInfrastructure]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RustInfrastructure.md
[Shim]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Shim.md
[SideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[Water]: https://github.com/CodeEditorLand/Water
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
