//! # Inline::Runtime: the OXC runtime helpers, inlined where they are imported
//!
//! ## Contract
//!
//! - `Fn(<Code>) -> String`: replaces every import of one of the four OXC
//!   runtime helpers (`decorate`, `decorateParam`, `decorateMetadata`,
//!   `usingCtx`) with that helper's definition under the imported local name,
//!   and rewrites the CommonJS `var <Local> = require("@oxc-project/runtime/
//!   helpers/<Name>")` form the server emitter also produces.
//! - `MUST` leave an import or require of anything else exactly as emitted
//!   (mechanism: `Imported` returns `None`).
//! - `MUST` rename the helper definition to the local name the emitter chose
//!   (mechanism: `Canonical` prefix match in `Definition`).
//! - `MUST` cut the helper's export so two inlined helpers do not declare
//!   `default` twice: the trailing `export { ... }` block esbuild emits
//!   (mechanism: `find("\nexport {")`) and the `export default ` keyword OXC's
//!   transpile emits after the doc comment (mechanism: `find("export default
//!   ")`).
//! - Refuses a partial substitution: only the exact helper module specifier is
//!   matched (mechanism: `contains` on the quoted
//!   `@oxc-project/runtime/helpers/...` path).
//!
//! ## Limits
//!
//! - Does not parse JavaScript: it matches single-line default imports by text,
//!   so a multi-line or aliased import is left as emitted.
//! - Assumes the input is JavaScript; annotations cannot reach the runtime
//!   because the helper definitions are compiled at build time from the typed
//!   sources beside this module.
//! - Does not preserve a missing trailing newline: every input line is emitted
//!   with a newline.
//!
//! Because: OXC's inline mode is `unreachable!` in every available version and
//! `@oxc-project/runtime` exists in no `node_modules` here; inlining removes
//! the dependency and matches what `tsc` does.

pub mod Contract;

pub mod Fn;

pub mod Helper;
