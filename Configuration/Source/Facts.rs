//! # Facts: what VSCode's source declares, derived by OXC
//!
//! ## What this is
//!
//! Derived facts about the pinned upstream source that other Elements need as
//! data: today the service identifiers `createDecorator('...')` declares.
//!
//! ## Why it exists
//!
//! A consumer that hand-writes VSCode's service ids, command names or method
//! tables is maintaining a second declaration of something Rest can read from
//! source. OXC gives Rest the semantic answer; the fact is written down as an
//! artefact so a consumer reads it rather than greps or guesses.
//!
//! ## What it refuses
//!
//! - A file that does not parse: skipped, never guessed at - a partial service
//!   list would look complete.
//! - A `createDecorator` call whose argument is not a string literal: not a
//!   declared service id.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// The IPC channels registered in the upstream source.
pub mod Channels;

pub mod Enums;

/// One pass over the upstream source feeding every fact collector.
pub mod Scan;

/// The extension-host RPC proxies the upstream source declares.
pub mod Proxies;

/// The host-condition sites the upstream source asks about.
pub mod Conditions;

/// The commands the upstream source registers.
pub mod Commands;

/// The declarations the upstream source makes (interfaces, types, classes,
/// enums).
pub mod Schemas;

/// The service identifiers declared in the upstream source.
pub mod Services;

/// The state enums (`const enum ...State|Phase|Kind|Reason|Mode|Constants`).
pub mod StateFamilies;

/// The `onDid*` events declared on interfaces and classes.
pub mod Events;

/// Unclaimed AST motifs counted in the same pass.
pub mod Mine;

pub mod IpcRendererUse;

pub mod ChannelCall;

pub mod VscodeApi;

pub mod TauriCommand;

pub mod Contribution;

/// One generic matcher over the declared `FactKind` patterns.
pub mod Match;

/// The fact families declared as patterns over the source AST.
pub mod Kinds;
