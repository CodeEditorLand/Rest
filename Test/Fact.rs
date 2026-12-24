//! # Test::Fact: `Fact` macro expanded against the real store
//!
//! ## Contract
//!
//! - `Fact::Services! { "../../Target/Knowledge.redb" }`: expands the
//!   `Services` table and `Known` membership from the redb Service table.
//! - Suite asserts `Services.len() > 700`, `Known("fileService")` and
//!   `Known("telemetryService")` are true, and `Known("notARealService")` is
//!   false.
//! - Refuses an undeclared service id as `Known == false` (mechanism:
//!   `assert!`).
//! - `scan_file_walk_excludes_test_fixtures`:
//!   `LibraryRest::Fact::Scan::File::Fn` selects product `.ts`/`.tsx` and skips
//!   `test`/`tests`/`__tests__` segments and `*.test.ts` names (mechanism:
//!   `Is_Test`).
//! - `cosmetic_poison_leaves_commands_unchanged`: appending a comment line or
//!   whitespace to a pinned module does not change the commands
//!   `Fact::Declaration::Commands::From` extracts (the cosmetic-poison direction of the
//!   environment test).
//! - `helper_parameter_extension_points_resolve_from_call_sites`: the pinned
//!   `chatPromptFilesContribution.ts` helper `registerChatFilesExtensionPoint`
//!   forwards its `point` parameter to `registerExtensionPoint`; `Fact::Analysis::Match`
//!   resolves the 4 `ChatContributionPoint` ids through the helper's call
//!   sites, and `Fact::Scan::Collect::Fn` on that file yields 4 extension
//!   points.
//! - `menu_array_items_extract_and_same_command_rows_keep_distinct_keys`:
//!   `appendMenuItems` array items extract via `Fact::Member::Menus::Fn`; two
//!   same-command appends in one module keep distinct `Command@Group@Module@
//!   Line` keys.
//! - `menu_rows_all_extract_distinct_keys_and_preserve_old_rows`: the whole
//!   pinned tree yields 608 menu rows, 608 distinct keys, and preserves every
//!   row of the previous 504-row `Generated/Fact/menus.json`.
//! - `events_nested_type_literal_is_not_attributed_to_enclosing_service`: a
//!   nested object type literal inside a constructor/options parameter does not
//!   leak `onDid*` rows onto the enclosing class (`Fact::Member::Events::From`).
//!
//! ## Limits
//!
//! - Depends on the generated `Target/Knowledge.redb` store.
//! - Asserts membership only, not the service metadata or table order.
//! - The walk test uses a scratch tree of empty modules; it does not parse
//!   them.
//! - The helper-parameter test pins one file and one helper shape (a direct
//!   argument at the parameter's index); other helper shapes are not covered.
// Services: expanded from the redb Service table.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

Fact::Services! { "../../Target/Knowledge.redb" }

pub mod Services;
pub mod Scan;
pub mod Commands;
pub mod Consts;
pub mod Match;
pub mod Menus;
pub mod Events;
