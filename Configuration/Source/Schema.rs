//! # Schema: the VS Code TypeScript schema parser
//!
//! ## Contract
//!
//! - `Fn(<LanguageFeatures>, <ExtHost>, <Out>) -> Result<usize, String>`:
//!   derives the `vscode.d.ts` path from `ExtHost`, parses all three files and
//!   writes `<Out>/Schema.json`; returns the extracted language-feature
//!   declaration count (interface fields + interface methods + `languages`
//!   methods).
//! - `Fn_With_API(<LanguageFeatures>, <ExtHost>, <VSCodeDts>, <Out>) ->
//!   Result<usize, String>`: same, with an explicit `vscode.d.ts` path.
//! - `Model_Fn(<LanguageFeatures>, <ExtHost>) -> Result<Model, String>`: parses
//!   all three sources (deriving `vscode.d.ts` from `ExtHost`) and returns the
//!   full model including `API`.
//! - `Fn_With_Model(<Model>, <Out>) -> Result<usize, String>`: writes
//!   `<Out>/Schema.json` from an already parsed model without re-parsing, for
//!   callers that reuse one model across stages.
//! - `Parse::Fn(<LanguageFeatures>, <ExtHost>) -> Result<Model, String>`:
//!   returns the model with an empty `API`.
//! - `Parse::Fn_With_API(<LanguageFeatures>, <ExtHost>, <VSCodeDts>) ->
//!   Result<Model, String>`: returns the model including `API`.
//! - `Parse::API(<VSCodeDts>) -> Result<Vec<API::SchemaAPI>, String>`: returns the
//!   exported namespace functions sorted by `(Namespace, Name)` with overloads
//!   in source order.
//! - `Parse::Types(<VSCodeDts>) -> Result<Types, String>`: returns the
//!   `vscode.d.ts` declaration inventory (interfaces, classes, enums, aliases,
//!   events, namespaces, variables, functions).
//! - `API_Params(<Model>) -> BBTreeMap<String, Vec<API_Param>>`: maps
//!   `<Namespace>.<Name>` to the first source-order overload's parameters.
//! - `Method` carries structured `Params` (name, exact type text, optionality
//!   and rest flag from the OXC formal parameter list) and the exact `Return`
//!   type text; `Signature` is rendered from them through OXC codegen
//!   (`Render_Signature`). `API_Param` keeps its name/type/optional shape.
//! - `MUST` copy every identifier and type text verbatim from the AST; names
//!   are never guessed or normalized, so near-duplicates stay distinct.
//! - Refuses a missing or unparsable source file (mechanism: `Result` naming
//!   the path and every parse diagnostic).
//! - Refuses a missing `ILanguageFeaturesService` interface or `languages`
//!   object, or more than one of either (mechanism: `Result`), never an empty
//!   schema.
//! - Refuses a missing `declare module 'vscode'` block (mechanism: `Result`
//!   naming the path).
//! - Declares the `Model` category (`Shape`, `Operation`, `Build`, `Collect`,
//!   `Parse`, `API`) and the `Sources` category (`Fixture`, `Inventory`,
//!   `Protocol`, `Types`, `Unified`); each category router declares its
//!   children from `Schema/<Child>.rs`.
//! - Public re-export contract: `pub use Model::*;`, `pub use Sources::*;`
//!   preserve every old path `Schema::<Child>`.
//!
//! ## Limits
//!
//! - No regex, line scan or token matching decides a fact; every fact comes
//!   from an OXC AST node.
//! - Only `readonly <field>: LanguageFeatureRegistry<T>` interface properties
//!   are recorded as `Field`; other properties are skipped.
//! - Interface methods are recorded by exact name; `languages` object members
//!   are recorded only when named `register*Provider`.
//! - `Method.Params` carries name, type, optionality and rest flag only;
//!   default values, `this` parameters and method type parameters are not
//!   captured.
//! - `Method.Signature` is OXC codegen output: object-literal parameter or
//!   return types render multi-line, unlike the old whitespace-collapsed slice;
//!   identifier and simple type signatures stay single-line.
//! - `API_Params` keeps only the first overload per `<Namespace>.<Name>`; every
//!   overload stays in `Model.API`.
//! - `Fn` derives `vscode.d.ts` only from the standard `extHost.api.impl.ts`
//!   layout (`<Editor>/src/vs/workbench/api/common/` ->
//!   `<Editor>/src/vscode-dts/vscode.d.ts`).
//! - `Slice` collapses whitespace and clamps out-of-range spans.

pub mod Model;

pub mod Sources;

pub use Model::*;

pub use Sources::*;
