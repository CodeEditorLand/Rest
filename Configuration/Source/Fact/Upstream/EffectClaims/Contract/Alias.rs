//! # Fact::Upstream::EffectClaims::Alias: domain-prefix to wire-prefix aliases
//!
//! ## Contract
//!
//! - `Const`: the `(domain prefix, wire prefix)` pairs upstream declares with a
//!   different prefix from the channel wire (`authentication:` -> `auth:`,
//!   `command:` -> `commands:`, `filesystem:` -> `file:`, `task:` -> `tasks:`,
//!   `workspace:` -> `workspaces:`).
//! - `MUST` be consulted only for `Known` resolution, never to rewrite a
//!   reflected method (mechanism: `Resolves::Fn`).
//!
//! ## Limits
//!
//! - A prefix not listed here is compared verbatim; an alias whose wire prefix
//!   is absent from the channel table still reports `Known == false`.
//! - Pairs are matched in declaration order.

/// Domain-prefix -> wire-prefix aliases: upstream declares the dotted claim
/// spelling, not the channel wire prefix, so the few prefixes that differ are
/// named here and used only for `Known` resolution.
pub const Const:&[(&str, &str)] = &[
	("authentication:", "auth:"),

	("command:", "commands:"),

	("filesystem:", "file:"),

	("task:", "tasks:"),

	("workspace:", "workspaces:"),
];
