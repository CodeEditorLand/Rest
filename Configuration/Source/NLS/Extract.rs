//! # NLS::Extract: read the keys a source declares
//!
//! ## Contract
//!
//! - `Read::Fn(Source: &str) -> BBTreeMap<String, String>`: parses `<Source>`
//!   as TypeScript and collects every `localize`/`localize2` call's key and
//!   default message into a key-to-default map; a call may use a bare
//!   identifier or the `nls.` receiver.
//! - `Read::Messages(Source: &str) -> Vec<String>`: parses `<Source>` as an
//!   unambiguous JavaScript module and returns every `localize`/`localize2`
//!   default message in source order, including repeated messages.
//! - `Read::Modules(Root: &Path) -> Vec<Module>`: walks `<Root>` the same way
//!   as `Tree`, and returns every module that declares at least one
//!   localization with its module id, keys and default messages in source
//!   order.
//! - `Read::Tree(Root: &Path) -> Vec<String>`: walks `<Root>` in sorted path
//!   order, reads every module source (never the generated `nls.messages.*` or
//!   a `.d.ts` declaration), and concatenates the messages over them.
//! - `MUST` keep the first default for a duplicate key (mechanism:
//!   `entry(...).or_insert(...)`).
//! - Refuses a key or value that is not a string literal: the call is ignored.
//! - Refuses a receiver other than bare `localize`/`localize2` or
//!   `nls.<those>`.
//!
//! ## Limits
//!
//! - Does not type-check or require `<Source>` to compile; it parses with
//!   `SourceType::ts()`/`SourceType::unambiguous()` and ignores parse
//!   diagnostics.
//! - Does not resolve keys built at run time or calls whose key or message is
//!   not a literal.
//! - `Tree` reads every JavaScript module under the root, including modules the
//!   server build did not compile from the pinned tree.
//! - `Tree` skips a file it cannot read; it does not report the refusal.
//! - `Modules` omits a module whose calls have no literal key and default
//!   message, and keeps only an array-of-string-literal `comment`.
//! - `Modules` treats only a string-literal or info-object key as a key.
//!
//! Because: extraction runs before compilation and needs only the syntax tree,
//! not type information; the server build reads the compiled modules it just
//! wrote, so the message list is a function of that tree.

pub mod Contract;

pub mod Helper;

pub mod Parse;

pub mod Read;

pub mod Visit;
