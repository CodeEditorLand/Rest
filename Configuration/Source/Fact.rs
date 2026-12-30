//! # Fact: what VSCode's source declares, derived by OXC
//!
//! ## Contract
//!
//! - `MUST` expose each fact family as its own child module; `Scan` owns the
//!   single pass over the upstream source and feeds every collector from the
//!   same AST.
//! - `MUST NOT` hand-write facts a consumer could read from the pinned source:
//!   each child derives its rows with OXC (mechanism: child collectors).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its derivation,
//!   refusals and limits.
//!
//! Schema index: this file declares its categories and holds no definition of
//! its own.
//!
//! Because: a consumer that hand-writes VSCode's service ids, command names or
//! method tables is maintaining a second declaration of something Rest can read
//! from source.

/// The matcher, the declared kinds and the mined motifs over the source AST.
pub mod Analysis;

/// The content-addressed snapshot committed with the generated fact tree.
pub mod Manifest;

/// The fact families, their inputs and the sections and outputs they feed.
pub mod Family;

/// The lock and staged all-or-nothing write of one fact generation.
pub mod Stage;

/// The declarations, services, channels, commands, proxies and conditions the
/// upstream source declares.
pub mod Declaration;

/// The constants, enums, events, menus and state families the source declares.
pub mod Member;

/// One pass over the upstream source feeding every fact collector.
pub mod Scan;

/// The caller surfaces the upstream source exposes (IPC, API, Tauri,
/// contribution).
pub mod Surface;

/// The upstream tables Land reflects: constants, lifecycle, shell, Tauri,
/// effect claims and the VS Code schema.
pub mod Upstream;
