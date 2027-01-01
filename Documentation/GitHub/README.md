# [`Rest`][Rest] ⛱️ - TypeScript Compiler and Output-Transform Element

[`Rest`][Rest] ⛱️ is the JavaScript and TypeScript compiler and output-transform
engine of CodeEditorLand. It compiles the pinned VS Code tree with OXC, rewrites
the compiled modules so they resolve under Land, bundles the workbench for
[`Sky`][Sky] 🌌, and owns the compiled VS Code tree.

Refer to [Architecture.md][Architecture] for architecture diagrams and component
maps, and [DeepDive.md][DeepDive] for the module-by-module walkthrough, tree
build pipeline, and bundle protocol.

---

## Table of Contents 📑

1. [Current Shape](#current-shape)
2. [Source Map](#source-map)
3. [Boundaries](#boundaries)
4. [Related Documentation](#related-documentation)

---

## Current Shape 🧭

- **Compiled tree owner.** [`Rest`][Rest] ⛱️ owns the compiled VS Code tree in
  `Target/Microsoft/VSCode` (`Target/Microsoft/VSCode/out/`,
  `Target/Microsoft/VSCode/extensions/`,
  `Target/Microsoft/VSCode/node_modules/`); consumers read it directly from
  there.
- **OXC pipeline.** `Configuration/Source/Compiler/` parses, transforms, and
  generates TypeScript in one allocator scope with OXC `0.163.0`;
  `Configuration/Source/Bundler/` wraps Rolldown; `Configuration/Source/Style/`
  compiles CSS through `lightningcss`.
- **Verb surface.** `Configuration/Source/CLI/Parser/Verb.rs` declares `Walk`,
  `Compile`, `Bundle`, `WorkbenchBundle`, `Watch`, `Land`, `Reach`, `Explore`,
  `Model`, `Fact`, `History`, `Server`, `Artifact`, `Provider`, and
  `Completions`. `Rest --help` prints them.
- **Tree build.** `Rest Server` compiles the dependency source tree, applies the
  rewrite/substitution/extension phases, and swaps the staged tree into
  `Target/Microsoft/VSCode`. `Product` selects the flavour (`Server`, `Static`,
  `ExtensionHost`, `ExtensionHostWorker`, `Desktop`, `IPC`).
- **Bundle protocol.** `Rest WorkbenchBundle` reads a
  `land.rest.bundle.request.v1` request and publishes a `land.rest.bundle.v1`
  manifest with the bundle files, runtime roots, and SHA-256 digests.
- **FileProtocol rewrite.**
  `Configuration/Source/Rewrite/Polyfill/FileProtocol.ts` routes
  `vscode-file://`, `vscode-userdata://`, `vscode-resource://`, and
  `vscode-remote://` reads and writes through [`Mountain`][Mountain] ⛰️'s
  `file:read` / `file:write` and `extensions:get`.
- **Driven by [`Maintain`][Maintain] 💪🏻.** [`Maintain`][Maintain] 💪🏻 invokes
  `Rest Compile`, `Rest Server`, and `Rest WorkbenchBundle`. Land builds a
  single Variant through `Maintain Build --Variant <name>` (with
  `--Profile <name>` selecting the profile).
- **Consumed by [`Sky`][Sky] 🌌.** [`Sky`][Sky] 🌌 loads the compiled tree
  through the package `@codeeditorland/rest` and the `land.rest.bundle.v1`
  manifest; [`Cocoon`][Cocoon] 🦋 loads the compiled JavaScript from
  `Target/Microsoft/VSCode/`.
- **Telemetry.** OTLP only, dev opt-in. `Configuration/Source/Main.rs` brings up
  the shared OTLP pipe for the [`Rest`][Rest] ⛱️ tier; release builds and
  `Capture=false` are no-ops.
- **Build scripts.** [`Maintain`][Maintain] 💪🏻 owns the build/update/format CLI;
  [`Rest`][Rest] ⛱️ keeps its own build scripts (`prepublishOnly.sh` and
  `Configuration/Source/prepublishOnly.sh`).

---

## Source Map 🗺️

| Path                                  | Purpose                                                            |
| ------------------------------------- | ------------------------------------------------------------------ |
| `Configuration/Source/Main.rs`        | Binary entry point                                                 |
| `Configuration/Source/Library.rs`     | Library root (`LibraryRest`)                                       |
| `Configuration/Source/CLI/`           | Verb parser, dispatch, and default walk                            |
| `Configuration/Source/Compiler/`      | OXC parse, semantic, transform, and generate stages                |
| `Configuration/Source/Bundle/`        | `land.rest.bundle.request.v1` / `land.rest.bundle.v1` protocol     |
| `Configuration/Source/Bundler/`       | Rolldown wrapper and single-file transpile                         |
| `Configuration/Source/Rewrite/`       | Tree rewrites, runtime payloads, and polyfills                     |
| `Configuration/Source/Server/`        | Compiled-tree build phases and staging                             |
| `Configuration/Source/Apply/`         | Contract, define, and fold application                             |
| `Configuration/Source/Substitute/`    | Provider substitution contracts and installation                   |
| `Configuration/Source/Classify/`      | Extension, source type, and module-format classification           |
| `Configuration/Source/Extension/`     | Built-in extension manifest and compilation                        |
| `Configuration/Source/Worker/`        | Worker bootstrap wrapping                                          |
| `Configuration/Source/Style/`         | CSS compilation and bundling through `lightningcss`                |
| `Configuration/Source/Configuration/` | Typed compile, stage, and profile options                          |
| `Configuration/Source/Layout/`        | Path facts for the product and the `Land` verb                     |
| `Configuration/Source/NLS/`           | Localization extraction, generation, and replacement               |
| `Configuration/Source/Schema/`        | VS Code TypeScript schema extraction                               |
| `Configuration/Source/Policy/`        | Authority for operations that weaken a trust boundary              |
| `Configuration/Source/Boundary/`      | Product-plane boundary gate                                        |
| `Configuration/Source/Assembly.rs`    | Composite assembly: materials, requires, and provides              |
| `Configuration/Source/NPM/Index.ts`   | npm entry point for `@codeeditorland/rest`                         |
| `Configuration/Source/Bin/Rest.ts`    | CLI wrapper that resolves and runs the platform binary             |
| `Configuration/Build.rs`              | Build script: version bake, runtime and rewrite-program TypeScript |
| `Configuration/Build/`                | Build-script helpers                                               |
| `Test/`                               | Integration and unit test targets                                  |
| `Target/Microsoft/VSCode/`            | Compiled VS Code tree (build artifact)                             |

---

## Boundaries 🚧

- **Not the build driver.** [`Maintain`][Maintain] 💪🏻 owns build orchestration,
  profiles, and variants; [`Rest`][Rest] ⛱️ exposes the verbs
  [`Maintain`][Maintain] 💪🏻 calls.
- **Not the protocol layer.** gRPC contracts and transport belong to the
  [`Vine`][Vine] 🌿 Element; [`Rest`][Rest] ⛱️ calls [`Mountain`][Mountain] ⛰️'s
  runtime RPCs from the rewritten polyfills.
- **Not the UI shell.** [`Sky`][Sky] 🌌 owns the workbench shell and bundle
  consumption; [`Rest`][Rest] ⛱️ produces the compiled tree and the bundle
  manifest it reads.
- **Not the extension host.** [`Cocoon`][Cocoon] 🦋 runs the compiled extension
  host; [`Rest`][Rest] ⛱️ compiles and places it.
- **Generated files are not source.** [`Rest`][Rest] ⛱️ authors no generated
  source tree under Configuration. The one checked-in generated file is
  `Configuration/Generated/ContributionLiveness.rs`, emitted by
  `Maintain ContributionGraph` for the opt-in `LAND_CONTRIBUTION_DCE` pass.
  Other outputs live under `Target/` and `OUT_DIR`.
- **Scope.** [`Rest`][Rest] ⛱️ does not edit `Documentation/Rust/**`,
  `Configuration/Generated/**`, `Source/Generated/**`, or `Target/**` as source;
  those are generated or build-artifact surfaces.

---

## Related Documentation 📖

- [Architecture.md][Architecture] - architecture, CLI, and integration points
- [DeepDive.md][DeepDive] - module map, tree build pipeline, and bundle protocol
- [RestSkyBundleProtocol][RestSkyBundleProtocol] - bundle request and manifest
  contract
- [Building][Building] - build commands and the single-Variant build model
- [BuildPipeline][BuildPipeline] - build pipeline integration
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
[Architecture]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/Architecture.md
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
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[RestSkyBundleProtocol]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/RestSkyBundleProtocol.md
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
