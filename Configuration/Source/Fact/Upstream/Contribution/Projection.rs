//! # Fact::Upstream::Contribution::Projection: one typed contribution registry from existing Rest facts
//!
//! ## Contract
//!
//! - Declares the leaves: `Constant` (`Constant::Schema`,
//!   `Constant::Artifact_Name`, `Constant::TypeScript_Name`,
//!   `Constant::Rust_Artifact_Path`, `Constant::TypeScript_Artifact_Path`,
//!   `Constant::Source_Path`, `Constant::Derived_Provenance`), `Row`
//!   (`Row::Command`, `Row::Menu`, `Row::Keybinding`, `Row::When_Clause`,
//!   `Row::Configuration`, `Row::View`, `Row::Activation`, `Row::Section`,
//!   `Row::Route_Row`), `Model` (the folded model), `Derive` (the pure fold),
//!   `Fold` (the derivation helpers), `Canonical` (the canonical text),
//!   `Render` (the typed artifacts), `Rows` (the typed store rows), `Column`
//!   (the typed column helpers), `Store` (route read, write and check) and
//!   `Test` (the unit tests).
//! - `Derive::Fn(&Contributions, &Commands, &Menus, &Keybindings, &Routes) ->
//!   Result<Model::Struct, String>`: folds the existing
//!   `Land.VSCodeContributions/1` fact, the typed `Command` / `Menu` /
//!   `Keybinding` store rows (the command vocabulary and its contribution
//!   references) and the typed `Store::Contract::Route` rows into one model:
//!   command dispatch descriptors (merged side, every derivation, source,
//!   execution owner, dispatch class, reply shape, handler key, argument
//!   contract key, capability, state, disable reason, enablement when-clauses,
//!   menu / keybinding / view references, activation reference count, route
//!   owner provenance, source owner), menu items, keybindings, unique
//!   when-clauses, configuration keys, views, activation events and one
//!   classified contributes section row per upstream section key (name,
//!   delivery route, extension count, declared unit count, typed entry count).
//!   Every extension section must classify through
//!   `Hosted::ExtensionManifest::ContributionSection::Enum` and its typed entry
//!   rows must equal its declared count, else an `Error` finding fails
//!   `Store::Write::Fn` and `Store::Check::Fn`; unknown sections never become
//!   silent gaps. The dispatch class is derived only from the typed rows (route
//!   facts, `oxc:APICommand`/`oxc:APICommandTarget` derivations, manifest
//!   owners, module paths, `_workbench.*` ids); no hand command lists or
//!   prefixes are consulted. Configuration rows reuse
//!   `ConfigurationModel::Derive` instead of re-parsing the manifest.
//! - `Store::Refuse_Errors::Fn(&Model) -> Result<(), String>`: the drift gate.
//!   Unresolved menu or keybinding commands, `onCommand:` activation targets
//!   and view containers are reported on `Model::Struct.Findings` as `Warning`
//!   findings; `Error` findings fail the stage.
//! - `Canonical::Fn(&Model) -> String`: deterministic, language-neutral text of
//!   the typed rows hashed into `Model::Struct.Digest`.
//! - `Render::Rust::Fn(&Model)` / `Render::TypeScript::Fn(&Model)`:
//!   deterministic folded projections with a provenance header, schema tag and
//!   digest. Both carry one typed dispatch row per unique command id (ID,
//!   merged side, source, owner, dispatch class, reply shape, handler key,
//!   argument contract, routed flag, capability, state, disable reason) plus
//!   the schema, digest, source and count constants. The Rust artifact uses
//!   typed enums, one shared string pool, packed columns, a const
//!   `Build_Commands` builder and the lookup accessors
//!   (`Contribution_Command_Of`, `Contribution_Gateway_Index`,
//!   `Contribution_Gateway_Routed`, `Contribution_Gateway_Relay_IDs`,
//!   `Contribution_Gateway_Arguments`); the TypeScript artifact carries the
//!   typed row array and `ContributionCommandOf`. Both artifacts also carry the
//!   typed keybinding rows (`CONTRIBUTION_KEYBINDINGS`, the startup seed
//!   source) and the classified contributes section rows
//!   (`CONTRIBUTION_SECTIONS`). Every full command, menu, keybinding,
//!   when-clause, configuration, view, activation and classified contributes
//!   section row is published to `Target/Knowledge.redb` as
//!   `Derived::ContributionRegistry` rows.
//! - `Rows::Fn(&Model) -> Vec<Store::Derived::Row::DerivedRowType>` builds
//!   those typed rows, keyed `<Table>/<Index>`.
//! - `Store::Write::Fn(RustDir, TypeScriptDir, StorePath, &Contributions)`:
//!   reads the typed `Command`/`Menu`/`Keybinding` rows from the shared redb
//!   store at `StorePath` (no staged JSON fact tables), derives once, writes
//!   both typed artifacts only when their bytes changed, and returns 1.
//! - `Store::Check::Fn(StorePath, &Contributions, Rust_Committed,
//!   TypeScript_Committed)`: re-derives from the same typed store rows, refuses
//!   dispatch-completeness errors (missing catalog ids, unknown classification
//!   values, native or relay rows without a handler key, disabled rows without
//!   a reason, reply mismatches) and refuses a stale Rust or TypeScript
//!   artifact without writing anything.
//!
//! ## Limits
//!
//! - The projection owns transport and typed source emission; Mountain and Sky
//!   decide how to execute commands and render menus. Full rows live in the
//!   shared redb store under the dedicated
//!   `Derived::Kind::ContributionRegistry` table; the compiled Rust keeps all
//!   unique command dispatch rows, the keybinding rows (the startup seed
//!   source) and the classified contributes section rows, and the in-memory
//!   `BBTreeMap` index is built from those rows.
//! - `Handler_Key` is the route handler name for a routed command, `Relay` for
//!   workbench-internal `_workbench.*` commands owned by Sky, and empty when no
//!   Mountain-side handler key exists (extension commands keep their existing
//!   proxy / renderer fallback). `Arguments` is the argument contract key
//!   validated before a native handler runs (the route handler key), empty when
//!   there is no local argument contract. `Enablement` is the unique sorted set
//!   of when-clause expressions attached to the command by menus and
//!   keybindings; `Views` are the views contributed by the command's manifest
//!   owners.
//! - Dynamic command expressions in menu/keybinding rows remain literal text;
//!   unresolved references are warnings, never guessed handlers.

pub mod Canonical;

pub mod Column;

pub mod Constant;

pub mod Derive;

pub mod Fold;

pub mod Model;

pub mod Render;

pub mod Row;

pub mod Rows;

pub mod Store;

#[cfg(test)]
mod Test;
