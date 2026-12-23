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
//! Schema index: this file declares its children and holds no definition of its
//! own.
//!
//! Because: a consumer that hand-writes VSCode's service ids, command names or
//! method tables is maintaining a second declaration of something Rest can read
//! from source.

/// The IPC channels registered in the upstream source.
pub mod Channels;

/// The string-valued enum members the source declares, for resolving enum keys.
pub mod Consts;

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

/// The `ipcRenderer.invoke/send/on` callers as surfaces.
pub mod IPCRendererUse;

/// The `channel.call(method, arg)` sites as surfaces.
pub mod ChannelCall;

/// The `vscode.<namespace>.<member>` reads as surfaces.
pub mod VSCodeAPI;

/// The `#[tauri::command]` functions as Tauri surfaces.
pub mod TauriCommand;

/// The extension manifest `contributes` entries as surfaces.
pub mod Contribution;

/// One generic matcher over the declared `FactKind` patterns.
pub mod Match;

/// The menu items the source appends, in both call shapes.
pub mod Menus;

/// The fact families declared as patterns over the source AST.
pub mod Kinds;

/// The prompt and agent source folders the upstream source declares.
pub mod PromptLocations;

/// The Sky shell variants mapped onto Wind's route catalog.
pub mod RouteShell;

/// VS Code's lifecycle phases reflected from its `LifecyclePhase` enum.
pub mod LifecyclePhase;

/// The upstream exported constants Land mirrors, reflected with origins.
pub mod Constants;

/// Mountain's Tauri configuration reflected as key rows with origins.
pub mod TauriConfig;

/// Mountain's Track/Effect domain claim table reflected from `Matches` arms.
pub mod EffectClaims;

/// VS Code's language-feature schema derived through the borrowed parser.
pub mod VSCodeSchema;
