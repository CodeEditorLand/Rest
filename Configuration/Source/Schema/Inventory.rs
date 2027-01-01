//! # Schema::Inventory: declaration and shape inventories
//!
//! ## Contract
//!
//! - `Dts`: counts top-level namespaces (including ambient declarations without
//!   `export`), exported top-level declarations and namespace members of
//!   `vscode.d.ts`, plus each namespace's exported member surface row
//!   (`Namespace`, `Name`, declaration `Kind` and raw leading `Documentation`)
//!   in source order.
//! - `Dts` serializes with camelCase keys (`namespaces`, `declarations`,
//!   `members`, `surface`) and deserializes back to the same inventory.
//! - `Protocol`: counts exported `*Shape` interfaces, `$` methods, `$register*`
//!   methods and `createProxyIdentifier` calls of `extHost.protocol.ts`, plus
//!   each `*Shape` interface name and its exact `$` method names in source
//!   order.
//! - `Parse::Fn(<Text>, <Path>) -> Result<Dts, String>`: parses `vscode.d.ts`
//!   with Rest/OXC and walks the `declare module 'vscode'` block.
//! - `Parse::Protocol(<Text>, <Path>) -> Result<Protocol, String>`: parses
//!   `extHost.protocol.ts` with Rest/OXC and walks top-level declarations and
//!   calls.
//! - `MUST` walk every top-level namespace declaration in `declare module
//!   'vscode'`, exported or bare ambient: each counts as a namespace and
//!   contributes its exported members to `Surface`; members are the immediately
//!   exported declarations (nested namespace declarations count as members
//!   without descending), and only `const` top-level variables count as
//!   declarations.
//! - Refuses unparsable source (mechanism: `Result` naming the file and every
//!   diagnostic).
//!
//! ## Limits
//!
//! - Only the `declare module 'vscode'` block is inspected in `vscode.d.ts`.
//! - Only declarations with recognized kinds are counted: top-level namespace
//!   declarations count with or without `export` (ambient module exports),
//!   other top-level declarations and namespace members count only when
//!   exported.
//! - Shape interfaces counted in `Shapes`/`Shape_Names` are top-level exported
//!   interfaces whose name ends with `Shape`; `Shape_Methods` additionally
//!   retains `Shape` followed by ASCII digits (for example `Shape2`). Methods
//!   are counted when their key starts with `$`; existing counts exclude the
//!   digit-suffixed interfaces.
//! - `Shape_Signatures` covers every `*Shape` interface (including `ExtHost*`
//!   and digit-suffixed `Shape2`) with rich parameter, return, type-reference,
//!   generic, event and register facts, while `Shape_Methods` keeps the exact
//!   `$` method-name lists consumed by Emit/RPC/Vine.

#[path = "Inventory/Dts.rs"]
pub mod Dts;

#[path = "Inventory/Protocol.rs"]
pub mod Protocol;

#[path = "Inventory/Shape_Digits.rs"]
pub mod Shape_Digits;

/// AST parsers for the declaration and protocol inventories.
#[path = "Inventory/Parse.rs"]
pub mod Parse;
