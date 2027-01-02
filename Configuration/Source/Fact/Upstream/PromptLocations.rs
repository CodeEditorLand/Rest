//! # Fact::Upstream::PromptLocations: the prompt and agent source folders VSCode declares
//!
//! ## Contract
//!
//! - Declares the leaves: `Pointer` (the upstream file suffix), `Family` (the
//!   folder family name), `Literal` (a literal or plain template), `Resolve`
//!   (one path expression through the table), `Member` (the member name a
//!   `source`/`storage` names) and `Spelling` (the row's own keys).
//! - `Fn(<Text>, &Program, <Relative>) ->
//!   Vec<Common::Agent::Directory::Type::Row::Struct>`: resolves every
//!   top-level `const NAME = '...'` string and every top-level `const NAME = [
//!   { path, source, storage } ]` row; a `path` resolves through a string
//!   literal, a substitution-free template, a constant identifier, `a + b` or
//!   parentheses around one of those.
//! - `MUST` carry the symbol origin of every row as `<Relative>#<Family>.<Name>`
//!   (the declaring file plus declaration family and name) so a consumer can
//!   point back to the upstream declaration (mechanism: `Origin`).
//! - `MUST` keep declaration order: constants first, then array rows in array
//!   order (mechanism: two passes over `Program.body`).
//! - Refuses a row whose `path` cannot be resolved by skipping it (mechanism:
//!   `Option`/`continue`), never by guessing.
//!
//! ## Limits
//!
//! - Reads only top-level declarations of the one file; an imported constant or
//!   a spread into an array is not followed.
//! - Does not evaluate arbitrary expressions: only literals, plain templates,
//!   identifiers and `+` concatenation.
//!
//! Because: the paths are upstream knowledge; the pointer file and the stable
//! declaration identities let the build re-derive them whenever VSCode updates
//! the file.

pub mod Family;

pub mod Fn;

pub mod Literal;

pub mod Member;

pub mod Pointer;

pub mod Resolve;

pub mod Spelling;
