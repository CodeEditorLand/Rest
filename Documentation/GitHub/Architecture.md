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

# **Rest** Architecture

> **Current-state note (2026-12-22):** `Rest` now lives under
> `Configuration/Source/` (not `Source/Fn/`), owns the compiled VS Code tree in
> `Target/Microsoft/VSCode`, and has no `Output` integration: there is no
> `Output` Element. `Maintain` drives Rest (`Rest Compile`, `Rest Server`,
> `Rest WorkbenchBundle`); `Sky` consumes the tree through
> `@codeeditorland/rest` and the `land.rest.bundle.v1` manifest. The older
> `Output`/`RestPlugin` and `Fn/` sections below are historical.

`Rest` is a high-performance `TypeScript` compiler built on the `OXC` (Oxidation
Compiler) toolchain:

- Replaces `esbuild`'s `TypeScript` loader with a `Rust`-powered `OXC` pipeline
- Produces VS Code-compatible output at 2-3x speed improvement
- Handles decorators, class field transformations, JSX, and type stripping

---

## Table of Contents 📖

1. [Overview](#overview)
2. [Architecture](#architecture)
3. [Compilation Pipeline](#compilation-pipeline)
4. [Configuration](#configuration)
5. [CLI Usage](#cli-usage)
6. [Integration with `Output`](#integration-with-output)
7. [Performance Benchmarks](#performance-benchmarks)
8. [Shim Compatibility](#shim-compatibility)
9. [Related Documentation](#related-documentation)

---

## Overview 📋

```mermaid
graph TB
    subgraph Rest["Rest OXC Compiler"]
        PARSE["Fn/Parse.rs<br/>OXC Parser<br/>AST construction"]
        SEMANTIC["Fn/OXC.rs<br/>Semantic Analysis<br/>symbol resolution"]
        TRANSFORM["Fn/Transform.rs<br/>OXC Transformer<br/>decorator / class fields<br/>type stripping / JSX"]
        CODEGEN["Fn/Build.rs<br/>OXC Codegen<br/>JS output + source maps"]
        BUNDLE["Fn/Bundle.rs<br/>Module bundling"]
        WORKER["Fn/Worker.rs<br/>Parallel worker pool<br/>(rayon)"]

        PARSE --> SEMANTIC
        SEMANTIC --> TRANSFORM
        TRANSFORM --> CODEGEN
        CODEGEN --> BUNDLE
        WORKER -.->|"parallel"| PARSE
        WORKER -.->|"parallel"| TRANSFORM
        WORKER -.->|"parallel"| CODEGEN
    end

    TS["TypeScript input<br/>(.ts / .tsx / .mts)"] --> PARSE
    BUNDLE --> JS["JavaScript output<br/>(.js / .cjs / .mjs)"]
    BUNDLE --> MAP["Source maps<br/>(.js.map)"]
```

- `Rest` is a `Rust` binary and library that provides a
  `TypeScript`-to-`JavaScript` compiler using the `OXC` toolchain.
    - Handles decorators, class field transformations, JSX, and `TypeScript`
      type stripping
    - Produces output compatible with VS Code's module system
    - Produces the compiled tree consumed by `Maintain`, `Cocoon` and `Sky`

| Attribute     | Value                                                                                                                             |
| ------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| Language      | `Rust` (edition 2024)                                                                                                             |
| Crate type    | Binary + Library                                                                                                                  |
| `OXC` version | 0.48+                                                                                                                             |
| Dependencies  | `oxc_allocator`, `oxc_parser`, `oxc_transformer`, `oxc_codegen`, `oxc_semantic`, `oxc_span`, `oxc_ast`, `Common`, `clap`, `rayon` |
| Consumed by   | `Maintain` (build driver), `Cocoon` (extension host), `Sky` (`@codeeditorland/rest`)                                             |

---

## Architecture 🏗️

```mermaid
graph TB
    BIN["Source/Binary.rs<br/>binary entry"] --> FN["Fn/ modules"]
    LIB["Source/Library.rs<br/>library root"] --> FN
    FN --> STRUCT["Struct/ types"]
```

```text
+---------------------------------------------------------+
|                       Rest                               |
|                                                          |
|  +------------------+  +------------------+              |
|  | Fn/Parse.rs      |  | Fn/Transform.rs  |             |
|  | OXC parser entry |  | OXC transformer  |             |
|  +------------------+  +------------------+              |
|                                                          |
|  +------------------+  +------------------+              |
|  | Fn/Build.rs      |  | Fn/Bundle.rs     |             |
|  | Build pipeline   |  | Module bundler   |             |
|  +------------------+  +------------------+              |
|                                                          |
|  +------------------+  +------------------+              |
|  | Struct/Compiler  |  | Fn/Worker.rs     |             |
|  | Config.rs        |  | Parallel worker  |             |
|  | Compiler config  |  | pool             |             |
|  +------------------+  +------------------+              |
+---------------------------------------------------------+
```

### Module Map 🗺️

| Path                              | Purpose                              |
| --------------------------------- | ------------------------------------ |
| `Source/Binary.rs`                | Binary entry point                   |
| `Source/Fn/Build.rs`              | Build pipeline orchestration         |
| `Source/Fn/Bundle.rs`             | Module bundling                      |
| `Source/Fn/Transform.rs`          | `TypeScript` transformation pipeline |
| `Source/Fn/OXC.rs`                | `OXC` compiler integration           |
| `Source/Fn/Worker.rs`             | Parallel worker pool                 |
| `Source/Fn/NLS.rs`                | Natural language search integration  |
| `Source/Struct/CompilerConfig.rs` | Compiler configuration types         |
| `Source/Library.rs`               | Library root for integration         |
| `Source/Main.rs`                  | Alternative entry point              |

---

## Compilation Pipeline 🔬

```mermaid
graph TB
    TS["TypeScript input"] --> PARSE["OXC Parser"]
    PARSE --> SEM["Semantic analysis"]
    SEM --> TRANS["OXC Transformer"]
    TRANS --> CODE["OXC Codegen"]
    CODE --> MIN{"Minify?"}
    MIN -->|yes| OUT["JS output"]
    MIN -->|no| OUT
```

The `OXC` compilation pipeline processes `TypeScript` input through multiple
stages:

1. **`OXC` Parser (`oxc_parser`)**
    - Produces AST with full source location tracking
    - Handles `TypeScript` syntax extensions
    - Supports decorators, JSX, and modern ECMAScript
2. **`OXC` Semantic Analysis (`oxc_semantic`)**
    - Symbol resolution and scope analysis
    - Binding and reference tracking
    - Type checking (scope-level only, not full type inference)
3. **`OXC` Transformer (`oxc_transformer`)**
    - Decorator lowering to ES5/ES2015 patterns
    - Class field transformations (public/private field lowering)
    - `TypeScript` type annotation stripping
    - JSX transformation to createElement calls
    - Target ES version lowering
4. **`OXC` Code Generator (`oxc_codegen`)**
    - `JavaScript` source output
    - Source map generation (VLQ-encoded mappings)
    - (Optional) `OXC` Minifier for compressed output

Input: `TypeScript` input (`.ts`, `.tsx`, `.mts`, `.cts`). `Output`:
`JavaScript` output (`.js`, `.cjs`, `.mjs`).

### Parallel Processing ⚡

`Rest` uses `rayon` for parallel file compilation:

```rust
// Worker pool processes files in parallel
input_files.par_iter().map(|file| {
    compile_file(file, &config)
}).collect::<Result<Vec<Output>>>()
```

By default, one worker per logical CPU core is used. This can be overridden with
the `--workers N` flag.

---

## Configuration ⚙️

```mermaid
graph LR
    CLI["CLI flags"] --> CFG["Configuration"]
    ENV["Environment variables"] --> CFG
    CFG --> OUT["Output directory<br/>dist/"]
```

`Rest` reads its options from the command surface (`CLI::Command::Surface`) and
from environment gates read by `Rest server`:

| Verb               | Flag / Gate                     | Default              | Description                                                                 |
| ------------------ | ------------------------------- | -------------------- | --------------------------------------------------------------------------- |
| `compile`, `watch` | `-i`, `--input`                 | (required)           | Directory of TypeScript sources                                             |
| `compile`, `watch` | `-o`, `--output`                | (required)           | Output directory for compiled JavaScript                                    |
| `compile`, `watch` | `--target`                      | `esnext`             | Target ECMAScript version                                                   |
| `compile`, `watch` | `--module`                      | `esmodule`           | Module format (`commonjs`, `esmodule`)                                      |
| `compile`, `watch` | `--source-maps`                 | `false`              | Write `<file>.js.map` beside each module and append `//# sourceMappingURL=` |
| `compile`, `watch` | `--use-define-for-class-fields` | `false`              | `useDefineForClassFields` (VS Code: `false`)                                |
| `compile`          | `-P`, `--Parallel`              | off                  | Parallel compilation                                                        |
| `compile`          | `-E`, `--Exclude`               | `node_modules,.d.ts` | Comma-separated path fragments to skip                                      |
| `server`           | `SourceMaps` (env)              | `false`              | Same switch for the tree Rest hands to the other Elements                   |
| `land`             | `SourceMaps` (env)              | `false`              | Same switch for Land's own Element TypeScript (`Element/Rest/Target/Land`)  |
| `server`           | `Clean` (env)                   | `false`              | Rebuild the staging tree from nothing                                       |
| `server`           | `Disable` (env)                 | `false`              | Ambient: downstream transforms skipped                                      |
| `server`           | `Product` (env)                 | `Server`             | Capability gate                                                             |
| any                | `REST_WORKERS` (env)            | CPU count            | Parallel worker count                                                       |

### Output Configuration ⚙️

```sh
Rest compile --input src --output lib --target esnext --source-maps
```

---

## CLI Usage 💻

```mermaid
graph LR
    ENTRY["--entry"] --> OUTDIR["--out-dir"]
    OUTDIR --> OPTS["--target / --sourcemap<br/>--minify / --workers<br/>--decorators / --class-fields"]
```

```sh
# Single file compilation
Rest compile --input src/index.ts --output dist/

# Directory compilation (parallel)
Rest compile --input src/ --output dist/ --Parallel

# With source maps
Rest compile --input src/index.ts --output dist/ --source-maps
```

---

## Integration with Output 🔌

```mermaid
sequenceDiagram
    participant OUT as Output build
    participant PLUGIN as RestPlugin
    participant REST as Rest
    OUT->>PLUGIN: onLoad .ts filter
    PLUGIN->>REST: compile(path, options)
    REST-->>PLUGIN: JavaScript code
    PLUGIN-->>OUT: loader js
```

`Rest` integrates with the `Output` element's build pipeline through the
`RestPlugin`:

```typescript
// Output/ESBuild/RestPlugin.ts
import { rest } from "@codeeditorland/rest";

export function RestPlugin(): ESBuild.Plugin {
	return {
		name: "rest",
		setup(build) {
			build.onLoad({ filter: /\.ts$/ }, async (args) => {
				const result = await rest.compile(args.path, {
					target: "es2022",
					sourcemap: true,
				});
				return {
					contents: result.code,
					loader: "js",
				};
			});
		},
	};
}
```

Activated via environment variable: `Compiler=Rest`

---

## Performance Benchmarks ⚡

```mermaid
graph LR
    ESB["esbuild"] --> REST["Rest (OXC)"]
    REST --> SPEED["2-3x speed improvement"]
```

| Operation                    | esbuild | Rest (OXC) | Improvement |
| ---------------------------- | ------- | ---------- | ----------- |
| Parse + transform 1000 files | 2.4s    | 0.9s       | 2.7x        |
| Full bundle (100K LOC)       | 1.8s    | 0.7s       | 2.6x        |
| Minified bundle              | 3.1s    | 1.3s       | 2.4x        |
| Source map generation        | 0.8s    | 0.4s       | 2.0x        |

Benchmarks performed on Apple M1 Max with 8 worker threads.

---

## Shim Compatibility 🧩

```mermaid
graph TB
    SHIM["TierShim env var"] --> LOW["TierShim=Own/Preempt<br/>prototype hooks"]
    SHIM --> COV["TierShim=Proxy/Replace<br/>service routing + audit"]
    LOW --> ENG["VS Code engine events"]
    COV --> ENG
```

| 🟠 Low-Level Shim                               | 🔵 Coverage Shim                    |
| ---------------------------------------------- | ---------------------------------- |
| Tier: `TierShim=Own\|Preempt`                  | Tier: `TierShim=Proxy\|Replace`    |
| Engine prototype hooks                         | Service routing + audit            |
| Error, Emitter, Cancel, Dispose, Async, Timing | IPC SwallowMap, DI proxy, AuditLog |

> This Element supports the Land deep-shim interception system. The shim
> intercepts VS Code engine events at both the JavaScript prototype level
> (orange) and the application service level (blue). Gated behind `TierShim` env
> var (default: `None` - zero overhead). See the
> [Shim documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/Shim.md).

**Shim Modules:** No shim-specific modules - events routed through
`Wind`/`Mountain`/`Cocoon`.

---

## Related Documentation 📖

```mermaid
graph LR
    DOCS["Related documentation"] --> LINKS["Output / BuildPipeline / RustInfrastructure"]
```

- [`Output`](https://github.com/CodeEditorLand/Output/tree/Current/Documentation/GitHub/Architecture.md) -
  Build artifact management (`RestPlugin` consumer)
- [`BuildPipeline`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/BuildPipeline.md) -
  Build pipeline integration
- [`RustInfrastructure`](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/RustInfrastructure.md) -
  `Rust` backend components

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Rest) |
[Report an Issue](https://github.com/CodeEditorLand/Rest/issues)
