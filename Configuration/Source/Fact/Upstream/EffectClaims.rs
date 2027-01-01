//! # Fact::Upstream::EffectClaims: the Land effect-claim row contract, classification and parity
//!
//! ## Contract
//!
//! - Declares the leaves: `Contract` (`Row` `{ Domain, Method, Kind, Known }`,
//!   `Write` (typed `Store::Upstream::EffectClaim` publish), `Normalise`
//!   (comparison spelling), `Resolves` (does an exact claim name a wire),
//!   `WireRow`/`Wires` (the channel table read)), `Classify` (origin
//!   classification over `Store::Upstream` protocol/API facts and channel
//!   wires), `Fn` (thin call into the canonical
//!   `Fact::Upstream::EffectClaimPolicy::Derive::Fn`) and `Parity`
//!   (`PolicyRow`, `Observe`, `Snapshot`, `Compare`).
//! - The canonical Land wire/domain-policy claim owner is
//!   `Fact::Upstream::EffectClaimPolicy`; it derives every claim from the
//!   Mountain policy sources and the channel wires without reading a previous
//!   Store row or the generated `Surface::Projection::EffectClaims` lookup.
//! - Classification and parity stay pure over given rows/facts; no claim, wire
//!   or count is listed here. `Store::Upstream::EffectClaim` rows are the one
//!   published claim table; `Store::Upstream::EffectClaimSnapshot` carries the
//!   parity/provenance summary.
//! - A domain is a leaf directory `<Name>/` with `Matches.rs` (predicate `Fn`)
//!   and normally `CreateEffect.rs` (constructor `Fn`), or a legacy flat
//!   `<Name>.rs` with `Matches` and `CreateEffect`. The domain name is the
//!   directory name or file stem; only top-level entries are read.
//! - `CreateEffect` literal arms are the `Exact` claim source for a domain
//!   whose predicate carries no literal; literal predicate forms (`==`,
//!   `starts_with`, `ends_with`, boolean combinations and plain match
//!   predicates) are the pattern claim source; a domain with no claim is the
//!   `Gate` wildcard. Exact claims resolve against `Common::IPC::Channel`
//!   wires.
//! - `MUST` derive every claim from the parsed module AST (`syn::File`), never
//!   by byte or line scanning; no wire name is listed here.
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
//!   to `:`); a domain prefix that differs from the wire prefix resolves
//!   through wire-derived prefix compatibility (equal, plural, or prefix-of),
//!   with no hand alias table.
//!
//! Because: the claim table was hand-listed in every domain's `Matches` and
//! duplicated the IPC vocabulary; reflecting it through one pure Land policy
//! owner makes the build the single author of the routing facts.

pub mod Contract;

pub mod Classify;

pub mod Fn;

pub mod Parity;
