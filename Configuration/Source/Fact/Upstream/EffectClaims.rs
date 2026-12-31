//! # Fact::Upstream::EffectClaims: the Track/Effect claim table reflected from source
//!
//! ## Contract
//!
//! - Declares the leaves: `Row` (`{ Domain, Method, Kind, Known }`), `Write`
//!   (the JSON table), `Normalise`
//!   (comparison spelling), `Resolves` (does an exact claim name a wire),
//!   `WireRow`/`Wires` (the channel table read), `Generated` (the committed
//!   generated rows), `Prune` (the retired exact-claim filter), `CurrentArms`
//!   (the domain constructor reader), `Array`, `Delegates`, `Function`, `Find`,
//!   `Forms`, `ExprForms`, `Arms`, `Patterns`, `IsMethod` and `Literal` (the
//!   `syn` readers).
//! - `Fn(<domains dir>, <channel file>) -> Result<Vec<Row::Struct>, String>`:
//!   parses every domain under Mountain's `Track/Effect/CreateEffectForRequest`
//!   with `syn`, extracts the method strings its predicate accepts and the
//!   literal arms its effect constructor dispatches, and resolves each exact
//!   string against the wire vocabulary owned by `Common::IPC::Channel`.
//! - A domain is a leaf directory `<Name>/` with `Matches.rs` (predicate `Fn`)
//!   and normally `CreateEffect.rs` (constructor `Fn`), or a legacy flat
//!   `<Name>.rs` with `Matches` and `CreateEffect`. The domain name is the
//!   directory name or file stem; only top-level entries are scanned, so helper
//!   directories without `Matches.rs` and `MainThread`'s subdomain directories
//!   are not domains, and a thin router contributes no duplicate rows.
//! - `CreateEffect` match arms are the claim source for a domain whose
//!   predicate carries no literal (the generated `Claims` shape), so such a
//!   domain can switch to `Claims` without circularity; a domain whose
//!   predicate has a literal keeps that predicate as its authority.
//! - A domain whose predicate delegates to `crate::EffectClaims::Matches` or
//!   `Claims` keeps its reflected kind (`Exact`/`Prefix`/`Suffix`/`Gate`) from
//!   the committed generated `Rows` table (the legacy generated EffectClaims file
//!   under the domains' `Configuration` ancestor), so switching a prefix domain
//!   does not lose its prefix claim on the next fact scan. Its `Exact` rows are
//!   pruned against the current `CreateEffect` literal arms (including nested
//!   family constructors), so a retired handler's stale exact claim is dropped
//!   on the next scan while pattern claims stay.
//! - `MUST` derive every claim from the parsed module AST (`syn::File`), never
//!   by byte or line scanning (mechanism: `syn` items, `ExprMatch` arms, `Pat`
//!   literals); no wire name is listed here.
//! - Refuses an unreadable domain directory, leaf/legacy module or channel
//!   file, and an unparseable leaf/legacy module or channel file with `Err`
//!   (mechanism: `Result`); a module without its predicate function is skipped,
//!   never guessed.
//!
//! ## Limits
//!
//! - `CreateEffect` arm scanning reads only literal patterns at the outer
//!   `match MethodName`; a guard or binding arm is not a claim.
//! - Vocabulary resolution is a normalised comparison (case, `.` and `:` folded
//!   to `:`); a domain prefix that differs from the wire prefix (`Authentication`
//!   vs `auth`, `Command` vs `commands`) resolves through wire-derived prefix
//!   compatibility (equal, plural, or prefix-of), with no hand alias table.
//!
//! Because: the claim table was hand-listed in every domain's `Matches` and
//! duplicated the IPC vocabulary; reflecting it makes the build the single
//! author of the routing facts.

pub mod Contract;

pub use Contract::Row;

pub mod Classify;

pub mod Fn;

pub mod Parity;

pub mod Pattern;

pub mod Syntax;
