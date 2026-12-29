//! # Declare: type declarations for the compiled tree's public modules
//!
//! ## Contract
//!
//! - `Fn::Fn(Out, Source) -> Result<usize, String>`: emits the `.d.ts` closure
//!   of the pinned modules Wind imports from the compiled tree
//!   (`vs/base/common/uri.ts`, `vs/base/common/buffer.ts`,
//!   `vs/base/parts/ipc/common/ipc.net.ts`, `vs/base/parts/ipc/common/ipc.ts`)
//!   into `<Out>/vs/` with `tsrs` (`--declaration --emitDeclarationOnly
//!   --noCheck --rootDir <Source>/vs --outDir <Out>/vs`), so consumers that
//!   import `@codeeditorland/rest/Target/Microsoft/VSCode/out/vs/...` through
//!   the pnpm link resolve the declaration beside the compiled module. Returns
//!   the number of `.d.ts` files written.
//! - `MUST` run `tsrs` in-process (mechanism: `tsrs_execute::execute::
//!   command_line`), the same vendored compiler the shared
//!   `Syntactic::TypeScript::Validate` session owns
//!   (`Substrate/Syntactic/Source/TypeScript/Validate/Support/Execute.rs`).
//! - Refuses a missing pinned `uri.ts`, a non-Success exit status, or an empty
//!   emission (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Emits only the `uri.ts` closure; the rest of `out` stays JS-only.
//! - The pinned source must exist at `<Source>/vs/base/common/uri.ts`.

/// The pinned modules whose declarations consumers resolve beside the compiled
/// modules (each entry is repo-relative under `vs/`).
pub mod Modules;

/// Emit the declaration closure of the public modules into `Out/vs`.
pub mod Fn;

/// Count the `.d.ts` files below a directory.
pub mod Count_Dts;
