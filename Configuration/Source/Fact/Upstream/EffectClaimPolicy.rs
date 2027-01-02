//! # Fact::Upstream::EffectClaimPolicy: the canonical Land wire/domain-policy effect-claim fact owner
//!
//! ## Contract
//!
//! - `Derive::Fn(<domains dir>, <channel file>) ->
//!   Result<Vec<Row::ContractRowRow>, String>`: derives the Land
//!   wire/domain-policy claim rows from the Mountain
//!   `Track/Effect/CreateEffectForRequest` policy sources (the domain `Matches`
//!   predicates and the literal `CreateEffect` arms, including MainThread's
//!   nested family constructors) and resolves each exact claim against the
//!   channel wire vocabulary owned by `Common::IPC::Descriptor::Table::Channels()`.
//! - The derivation is pure: it never reads a previous
//!   `Store::Upstream::EffectClaim` row and never reads the generated
//!   `Surface::Projection::EffectClaims` lookup, so the claim facts no longer
//!   depend on their own projection.
//! - A domain's literal predicate forms (`==`, `starts_with`, `ends_with`,
//!   boolean combinations and plain match predicates) are its policy claims; a
//!   domain whose predicate delegates to the generated `EffectClaims` lookup
//!   contributes its current `CreateEffect` literal arms. Every current arm not
//!   already an `Exact` claim is appended once, and a domain with no claim is
//!   the `Gate` wildcard row.
//! - `Derive::Input_Digest(<Land root>) -> String` is the canonical semantic
//!   digest of the policy inputs (domains directory + channel file) used by the
//!   Rest Fact side-pass cache; `Snapshot` records the parity/provenance row in
//!   `Store::Upstream::EffectClaimSnapshot`.
//! - `MUST NOT` list a claim, domain or wire name here; every name is read from
//!   the policy and channel sources.
//!
//! ## Limits
//!
//! - Reads only top-level domain entries; a nested `Matches.rs` is not a
//!   domain, and only `CreateEffect` literal patterns are exact claims.
//! - Vocabulary resolution is the shared `Contract::Resolves` comparison over
//!   the channel wires; no hand alias table exists.

pub mod Claims;

pub mod Derive;

pub mod Predicate;

pub mod Snapshot;

pub mod Source;
