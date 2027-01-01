//! # Fact::Surface::VSCodeAPI: `vscode.<namespace>.<member>` reads as surfaces
//!
//! ## Contract
//!
//! - `From(<Text>, <Program>, <Relative>) ->
//!   Vec<Store::Inventory::Surface::Type>`: every `vscode.<namespace>.<member>`
//!   member read as a `Store::Inventory::Surface` row with plane
//!   `RendererExtHost`, mechanism `vscode-api`, key `<namespace>.<member>` and
//!   source `<Relative>:<line>`.
//! - `Declared(<Model>) -> Vec<Store::Inventory::Surface::Type>`: every
//!   declared `vscode.<namespace>.<member>` API function from
//!   `Schema::Shape::Model.API` as a `Store::Inventory::Surface` row with plane
//!   `RendererExtHost`, mechanism `vscode-api`, key `<namespace>.<member>`,
//!   derivation `oxc:vscode-declared`, status `Derived`, provider `Unknown` and
//!   a signature built from the first source-order overload's parameters and
//!   return type.
//! - `MUST` record the line of the member expression (mechanism:
//!   `Match::Extract::Index`).
//! - `MUST` keep one declared row per `<namespace>.<member>` key: overloads
//!   share the key, so the first source-order overload supplies the signature.
//! - Refuses a member read whose receiver is not `vscode.<namespace>` as a row
//!   (mechanism: nested match on static member expressions).
//!
//! ## Limits
//!
//! - Does not filter test fixtures.
//! - Only static member expressions of depth two below the `vscode` identifier
//!   are recorded; a deeper chain records its inner two-level member.
//! - Leaves `Owner` empty and `Provider` `Unknown`; `Method` and `Signature`
//!   are empty.
//! - Declared rows have no line or file span in
//!   `Schema::Shape::Model::ShapeModelRow.API`; their `Source` is the declaration file
//!   name `vscode.d.ts`.
//!
//! Because: the extension API is the declared universe of what extensions can
//! call; as rows it joins to the schema and provider state.

pub mod Collector;

pub mod Declared;

pub mod Declared_Signature;

pub mod From;
