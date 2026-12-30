# [Rest][Rest] ⛱️ - Deep Dive

[Rest][Rest] ⛱️ is the JavaScript and TypeScript compiler and output-transform
engine of the Land ecosystem. It compiles the pinned VS Code tree with the OXC
toolchain, rewrites the compiled modules so they resolve under Land, bundles the
workbench for the [Sky][Sky] 🌌 shell, and owns the compiled VS Code tree in
`Target/Microsoft/VSCode`.

---

## Table of Contents 📑

1. [Architecture](#architecture)
2. [Key Modules](#key-modules)
3. [Compilation Data Flow](#compilation-data-flow)
4. [Tree Build Pipeline](#tree-build-pipeline)
5. [Bundle Protocol](#bundle-protocol)
6. [Integration Points](#integration-points)
7. [Configuration](#configuration)
8. [Related Documentation](#related-documentation)

---

## Architecture 🏗️

[Rest][Rest] ⛱️ is structured as a Rust library with a binary entry point. The
crate lives under `Configuration/Source/`; `Configuration/Build.rs` compiles the
runtime and rewrite-program TypeScript into `OUT_DIR`, and `Test/` holds the
test targets.

```mermaid
graph TB
    subgraph "Rest - compiler and tree builder"
        Binary["Configuration/Source/Main.rs<br/>binary entry"]
        Library["Configuration/Source/Library.rs<br/>library root"]
        CLI["Configuration/Source/CLI/<br/>Parser + Run + Path"]
        Compiler["Configuration/Source/Compiler/<br/>Stage + Lifecycle"]
        Bundle["Configuration/Source/Bundle/<br/>Manifest + Workbench"]
        Bundler["Configuration/Source/Bundler/<br/>Rolldown"]
        Server["Configuration/Source/Server/<br/>Run + Staging + Product"]
        Rewrite["Configuration/Source/Rewrite/<br/>Shapes + Pass + Resource + Polyfill"]
        Config["Configuration/Source/Configuration/<br/>typed options"]
    end

    subgraph "OXC toolchain"
        OXCParser["oxc_parser<br/>TypeScript / JSX"]
        OXCSemantic["oxc_semantic<br/>symbol table + enum eval"]
        OXCTransform["oxc_transformer<br/>decorators / class fields / target"]
        OXCCodegen["oxc_codegen<br/>JS output + source map"]
    end

    Binary --> CLI
    Library --> CLI
    CLI --> Compiler
    CLI --> Bundle
    CLI --> Server
    Compiler --> OXCParser
    Compiler --> OXCSemantic
    Compiler --> OXCTransform
    Compiler --> OXCCodegen
    Compiler --> Config
    Bundle --> Bundler
    Server --> Rewrite
    Server --> Config
```

---

## Key Modules 🗺️

| Path                                  | Description                                                                                                                                                                                           |
| :------------------------------------ | :---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Main.rs`        | Binary entry point; registers reducers, initializes OTLP telemetry, parses and dispatches the CLI                                                                                                     |
| `Configuration/Source/Library.rs`     | Library root (`LibraryRest`); declares the module tree                                                                                                                                                |
| `Configuration/Source/CLI/`           | Parser tree (`Configuration/Source/CLI/Parser/Verb.rs`), verb dispatch (`Configuration/Source/CLI/Run/Fn.rs`), and the default walk (`Configuration/Source/CLI/Path/`)                                |
| `Configuration/Source/Compiler/`      | One-file OXC pipeline (`Configuration/Source/Compiler/Stage/Parse.rs`, `Configuration/Source/Compiler/Stage/Transform.rs`, `Configuration/Source/Compiler/Stage/Generate.rs`) and build lifecycle     |
| `Configuration/Source/Bundle/`        | Workbench bundle protocol (`Configuration/Source/Bundle/Manifest/`, `Configuration/Source/Bundle/Workbench/`, `Configuration/Source/Bundle/Rolldown/`)                                                |
| `Configuration/Source/Bundler/`       | Rolldown wrapper and single-file transpile (`Configuration/Source/Bundler/Run.rs`, `Configuration/Source/Bundler/Build.rs`)                                                                           |
| `Configuration/Source/Rewrite/`       | Text rewrites and runtime payloads (`Configuration/Source/Rewrite/Shapes/`, `Configuration/Source/Rewrite/Polyfill/`, `Configuration/Source/Rewrite/Resource/`, `Configuration/Source/Rewrite/Pass/`) |
| `Configuration/Source/Server/`        | Compiled-tree build (`Configuration/Source/Server/Run/Fn.rs`, `Configuration/Source/Server/Staging/`, `Configuration/Source/Server/Product.rs`, `Configuration/Source/Server/Polyfill.rs`)            |
| `Configuration/Source/Apply/`         | Applies contracts, defines, and fold rules to a tree                                                                                                                                                  |
| `Configuration/Source/Substitute/`    | Provider substitution contracts and installation (`Configuration/Source/Substitute/Contract/`, `Configuration/Source/Substitute/Install/`)                                                            |
| `Configuration/Source/Classify/`      | Extension, source type, and module-format classification                                                                                                                                              |
| `Configuration/Source/Extension/`     | Built-in extension manifest derivation and compilation                                                                                                                                                |
| `Configuration/Source/Worker/`        | Worker bootstrap wrapping (`Configuration/Source/Worker/Bootstrap.rs`, `Configuration/Source/Worker/Detect.rs`)                                                                                       |
| `Configuration/Source/Style/`         | CSS compilation and bundling through `lightningcss`                                                                                                                                                   |
| `Configuration/Source/Configuration/` | Typed compile, stage, and profile options                                                                                                                                                             |
| `Configuration/Source/Layout/`        | Path facts (`Configuration/Source/Layout/Default/Fn.rs`, `Configuration/Source/Layout/Land.rs`)                                                                                                       |
| `Configuration/Source/NLS/`           | Localization extraction, generation, and replacement                                                                                                                                                  |
| `Configuration/Source/Schema/`        | VS Code TypeScript schema extraction                                                                                                                                                                  |
| `Configuration/Source/Policy/`        | Authority for operations that weaken a trust boundary                                                                                                                                                 |
| `Configuration/Source/Boundary/`      | Product-plane boundary gate                                                                                                                                                                           |
| `Configuration/Source/Assembly.rs`    | Composite assembly: materials, requires, and provides                                                                                                                                                 |
| `Configuration/Source/NPM/Index.ts`   | npm entry point for `@codeeditorland/rest`                                                                                                                                                            |
| `Configuration/Source/Bin/Rest.ts`    | CLI wrapper that resolves and runs the platform [`Rest`][Rest] ⛱️ binary                                                                                                                              |
| `Configuration/Build.rs`              | Build script: version bake, runtime and rewrite-program TypeScript                                                                                                                                    |
| `Configuration/Build/`                | Build-script helpers (`Configuration/Build/Compile.rs`, `Configuration/Build/Runtime.rs`, `Configuration/Build/Scripts.rs`, `Configuration/Build/Walk.rs`)                                            |
| `Test/`                               | Integration and unit test targets                                                                                                                                                                     |

The compiler stages delegate the extension-to-`SourceType` mapping to the shared
`Syntactic::TypeScript` boundary; `Configuration/Source/Classify/` keeps only
the small Rest-specific classifiers (extension, module format, source type
fallback).

---

## Compilation Data Flow 🔄

```mermaid
sequenceDiagram
    participant CLI as CLI / Maintain
    participant Compiler as Compiler::Stage
    participant Parser as OXC Parser
    participant Transformer as OXC Transformer
    participant Codegen as OXC Codegen
    participant Disk as Output Directory

    CLI->>Compiler: Compile(Source, Config)
    Compiler->>Parser: Parse(Source, SourceType)
    Parser->>Compiler: AST + diagnostics
    Compiler->>Transformer: Transform(AST, options)
    Note over Transformer: TypeScript strip\ndecorators / class fields\nJSX / target / module
    Transformer->>Compiler: Transformed AST
    Compiler->>Codegen: Generate(AST)
    Codegen->>Compiler: JavaScript text + optional map
    Compiler->>Disk: Write .js and .js.map
    Compiler->>CLI: Result (diagnostics on failure)
```

- `Compile` runs the OXC pipeline over one root and then applies the store's
  fold rules (`Apply::Defines`) to the output. `--Define` and `--DefineFile` add
  explicit globals after the store rules, and the provider-owned globals from
  `Common::Build::Define::Resolve` fill in values the caller did not supply.
- `Walk` builds one entry per call through `Build::Fn`, using the default
  compiler options. `Compile` and `Watch` build their options from the shared
  flags through `Configuration/Source/CLI/Run/Options.rs`.
- When `--Parallel` is set, per-file compilation fans out across files through
  the shared `Hosted::Execution::Worker` memory-aware compiler budget: bounded
  by CPU parallelism and available memory, or by a positive `REST_WORKERS`
  override clamped to CPU parallelism.
- A file that fails to compile makes the run fail; `Compiler::Lifecycle::Run`
  reports each diagnostic and returns an error rather than exiting zero.

---

## Tree Build Pipeline 🌲

`Rest Server` builds the compiled VS Code tree in ordered phases. Every phase
writes to the staging root; the live tree is replaced only by the final swap.

```mermaid
graph TB
    STAGE["Staging recover / clear / copy"] --> COMPILE["Compile dependency src -> out"]
    COMPILE --> DECLARE["Declare .d.ts closure"]
    DECLARE --> PACKAGES["Place runtime packages"]
    PACKAGES --> CARRY["Carry assets"]
    CARRY --> POLY["Polyfill bundles"]
    POLY --> PRODUCT["Resolve product policy"]
    PRODUCT --> SUBST["Install provider substitutions"]
    SUBST --> APPLY["Apply configured contracts"]
    APPLY --> PAYLOAD["Stylesheet payloads + accessor"]
    PAYLOAD --> PASSES["Builtin / Search / Telemetry / ExtHostShim / Asset"]
    PASSES --> GEN["Generated outputs"]
    GEN --> PLACE["Place artifacts"]
    PLACE --> MANIFEST["Extension packages + manifest"]
    MANIFEST --> EXTCOMP["Compile built-in extensions"]
    EXTCOMP --> SWAP["Staging swap"]
```

- **Staging.** `Staging::Recover` restores an interrupted swap, then the staging
  root is cleared. With `Clean` off, the previous tree is copied in first so an
  additive build keeps what earlier runs left.
- **Compile.** The pinned dependency source tree is compiled into its output
  directory with the profile options (`SourceMaps`, `Minify`, `StripComments`,
  `Mangle`).
- **Declarations.** `Declare::Fn` emits the `.d.ts` closure of the pinned
  modules [Wind][Wind] 🍃 imports from the compiled tree into `<Out>/vs/` with
  `tsrs`.
- **Packages.** The runtime packages the compiled tree references are placed
  into `Target/Microsoft/VSCode/node_modules/` beside the compiled output.
  `vsda` is omitted and the omission is reported; the server accepts the
  unsigned WebSocket handshake.
- **Carry and polyfills.** `Carry` copies assets from the source tree, and
  `Server::Polyfill` bundles the shell polyfills (`Telemetry`, `FileProtocol`,
  `IPCRenderer`, `Process`) into the tree's rewrite directory.
- **Product policy.** `Server::Product` resolves the store's fold rules, drag
  selectors, disabled/configured/sequential selections, and substitution
  contracts for the active variant.
- **Rewrites.** `Configuration/Source/Rewrite/` applies the tree rewrites:
  stylesheet payloads, the workbench accessor, the built-in extension scanner,
  the Mountain-backed search provider, telemetry endpoint rewriting, the
  extension-host shim save participant, and asset URL rewriting. `Expose`
  patches the three workbench-creating modules.
- **Generated and placement.** `Generated` writes the generated outputs and
  `Artifact::Server` places the tree's artifacts.
- **Extensions.** `Extension::Packages`, `Extension::Manifest`, and
  `Extension::Compile` place runtime packages for the built-in extensions, write
  the extension manifest, and compile extensions whose manifest declares a
  per-file output entry.
- **Swap.** `Staging::Swap` replaces the live tree with the staged tree.

A failed phase leaves the live tree untouched. Producer records are written when
the workspace knowledge store exists; a failed record prints and does not fail
the build.

---

## Bundle Protocol 📦

`Rest WorkbenchBundle` produces the [Rest][Rest] ⛱️–[Sky][Sky] 🌌 bundle. The
request is a `land.rest.bundle.request.v1` document; the result is a
`land.rest.bundle.v1` manifest beside the bundle files.

```mermaid
sequenceDiagram
    participant MAINTAIN as Maintain
    participant REST as Rest Bundle::Workbench
    participant ROL as Rolldown
    participant DISK as Bundle directory

    MAINTAIN->>REST: land.rest.bundle.request.v1
    REST->>REST: validate schema, variant, mode, entry, base
    REST->>ROL: bundle entry as browser ESM
    ROL-->>REST: entry chunk + chunks
    REST->>DISK: write staging files
    REST->>DISK: write manifest.json last
    REST->>DISK: publish staging as <Out>
    REST-->>MAINTAIN: land.rest.bundle.v1 manifest
```

- **Request.** `BuildID`, `Profile`, `Route`, `Variant`, `Mode`, `Entry`,
  `BaseURL`, `Shims`, `Overlays`, optional `Minify`, `Defines`, `Externals`,
  `SourceDigest`, `CacheKey`, and `OutDir`.
- **Variant entry.** `electron` maps to
  `Target/Microsoft/VSCode/out/vs/code/electron-browser/workbench/workbench.js`;
  `browser` and `workbench` map to
  `Target/Microsoft/VSCode/out/vs/code/browser/workbench/workbench.js`;
  `sessions` maps to
  `Target/Microsoft/VSCode/out/vs/sessions/electron-browser/sessions.js`.
- **Entry preparation.** The Electron and Sessions boots rewrite
  `await import(workbenchUrl)` to a literal relative import so Rolldown follows
  the workbench main.
- **Manifest.** The `land.rest.bundle.v1` document records the build identity,
  producer, profile, route, variant, mode, base, entry, shims, overlays, every
  bundle file with its byte length and SHA-256, the runtime roots, and the input
  digests.
- **Runtime roots.** `vscodeFileRoot` is the normalised request `baseURL` (the
  bundle mount under /RestBundle/<variant>/); `workerBase`, `nls`, and `product`
  keep naming the compiled tree at /Static/Application/.
- **Publishing.** The bundle is written into a sibling staging directory and
  published atomically with the manifest written last. The manifest does not
  embed the bundle contents; `Verify` checks only the files it lists.

---

## Integration Points 🔌

| Connecting Element          | Direction         | Mechanism                                     | Description                                                                                       |
| :-------------------------- | :---------------- | :-------------------------------------------- | :------------------------------------------------------------------------------------------------ |
| [**Maintain**][Maintain] 💪🏻 | Driver            | CLI invocation                                | `Maintain Build` runs [Rest][Rest] ⛱️ compile/server/workbench-bundle steps                       |
| [**Sky**][Sky] 🌌           | Consumer          | `@codeeditorland/rest` package                | [Sky][Sky] loads the workbench from [Rest][Rest] ⛱️'s compiled tree and the bundle manifest       |
| [**Cocoon**][Cocoon] 🦋     | Indirect consumer | Compiled artifacts                            | [Cocoon][Cocoon] loads the JavaScript produced by [Rest][Rest] ⛱️ from `Target/Microsoft/VSCode/` |
| [**Mountain**][Mountain] ⛰️ | Runtime RPC       | `file:read` / `file:write` / `extensions:get` | The rewritten `FileProtocol` resolves VS Code scheme reads and writes                             |

- **`@codeeditorland/rest`** exposes `run` and `getVersion` through
  `Configuration/Source/NPM/Index.ts`, and the [`Rest`][Rest] ⛱️ CLI wrapper
  `Configuration/Source/Bin/Rest.ts` resolves the platform binary in order:
  `REST_BINARY_PATH`, the workspace target builds, then the published copy.
- **`FileProtocol`** (`Configuration/Source/Rewrite/Polyfill/FileProtocol.ts`)
  is the sole owner of `vscode-file://` fetch interception. It routes
  `vscode-file://` `GET` to `file:read` and `PUT`/`POST` to `file:write`,
  resolves `vscode-resource://` extension authorities through `extensions:get`
  then `file:read`, and serves `vscode-remote://` only for local authorities.
- **`Target/Microsoft/VSCode`** is the compiled tree [Rest][Rest] ⛱️ owns. The
  `Target/` directory also carries `Target/NPM/Index.js`, `Target/Bin/Rest.js`,
  and the bundle output directory chosen by `--Out`.

---

## Configuration ⚙️

| Option            | CLI Flag / Variable                 | Default                     | Description                                                                           |
| :---------------- | :---------------------------------- | :-------------------------- | :------------------------------------------------------------------------------------ |
| Input path        | `-i`, `--Input`                     | required for `Compile`      | Directory or file to compile                                                          |
| Output path       | `-o`, `--Output`                    | required for `Compile`      | Destination directory for compiled JavaScript                                         |
| Parallel mode     | `--Parallel` / `REST_WORKERS`       | off / adaptive memory-aware | Enable parallel compilation with the memory-aware bounded fan-out                     |
| Target            | `--Target`                          | `esnext`                    | ECMAScript target                                                                     |
| Module            | `--Module`                          | `esmodule`                  | Module format (`commonjs`, `esmodule`)                                                |
| Class fields mode | `--UseDefineForClassFields`         | `false` (VS Code default)   | `useDefineForClassFields`; off matches VS Code's gulp build                           |
| Source maps       | `--SourceMaps` / `SourceMaps`       | `false`                     | Sibling `.map` files and `//# sourceMappingURL=`; off writes neither                  |
| Minify            | `--Minify` / `Minify`               | `false`                     | Trim whitespace in emitted JavaScript                                                 |
| Mangle            | `--Mangle` / `Mangle`               | `false`                     | Rename `#private` class members                                                       |
| Strip comments    | `--StripComments` / `StripComments` | `false`                     | Drop preserved comments                                                               |
| Generated output  | `--Generated`                       | `false`                     | Format and provenance-stamp modules as generated output                               |
| Product           | `Product`                           | `Server`                    | Flavour: `Server`, `Static`, `ExtensionHost`, `ExtensionHostWorker`, `Desktop`, `IPC` |
| Clean staging     | `Clean`                             | `false`                     | Rebuild the staging tree from nothing                                                 |
| Disable           | `Disable`                           | `false`                     | Skip payloads and downstream transforms                                               |
| UI fixes          | `DisableUIFixes`                    | `false`                     | Skip CSS/compositor/eager UI payloads only                                            |
| Lean packages     | `Lean`                              | none                        | Comma-separated deltas that drop runtime packages from placement                      |
| Variant           | `ProductFlavor`                     | none                        | Active variant that scopes the store's fold rules                                     |

`Configuration/Source/Configuration/` owns the typed option shapes. `Compile`
and `Watch` derive their options from `Configuration/Source/CLI/Run/Options.rs`,
starting from the default compiler options and overriding only what a flag
decides. Boolean gates are true only when the environment variable is the
literal `true` (`Configuration/Source/Flag.rs`).

---

## Related Documentation 📖

- [Rest Architecture](./Architecture.md) - architecture diagrams, CLI, and
  integration points
- [Rest README](./README.md) - index, current shape, source map, and boundaries
- [RestSkyBundleProtocol](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/RestSkyBundleProtocol.md) -
  bundle request and manifest contract
- [BuildPipeline](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/BuildPipeline.md) -
  build pipeline integration
- [RustInfrastructure](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/RustInfrastructure.md) -
  `Rust` backend components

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
