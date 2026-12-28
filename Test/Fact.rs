//! # Test::Fact: `Fact` macro expanded against the real store
//!
//! ## Contract
//!
//! - `Store::Foundation::Snapshot::Load::Fn` over
//!   `../../Target/Knowledge.redb`: reads the redb Service table.
//! - Suite asserts `Services.len() > 700`, `fileService` and `telemetryService`
//!   are present, and `notARealService` is absent.
//! - Refuses an undeclared service id as absent (mechanism: `assert!`).
//! - `scan_file_walk_excludes_test_fixtures`:
//!   `LibraryRest::Fact::Scan::File::Fn` selects product `.ts`/`.tsx` and skips
//!   `test`/`tests`/`__tests__` segments and `*.test.ts` names (mechanism:
//!   `Is_Test`).
//! - `cosmetic_poison_leaves_commands_unchanged`: appending a comment line or
//!   whitespace to a pinned module does not change the commands
//!   `Fact::Declaration::Commands::From` extracts (the cosmetic-poison
//!   direction of the environment test).
//! - `helper_parameter_extension_points_resolve_from_call_sites`: the pinned
//!   `chatPromptFilesContribution.ts` helper `registerChatFilesExtensionPoint`
//!   forwards its `point` parameter to `registerExtensionPoint`;
//!   `Fact::Analysis::Match` resolves the 4 `ChatContributionPoint` ids through
//!   the helper's call sites, and `Fact::Scan::Collect::Fn` on that file yields
//!   4 extension points.
//! - `menu_array_items_extract_and_same_command_rows_keep_distinct_keys`:
//!   `appendMenuItems` array items extract via `Fact::Member::Menus::Fn`; two
//!   same-command appends in one module keep distinct `Command@Group@Module@
//!   Line` keys.
//! - `menu_rows_all_extract_distinct_keys_and_preserve_old_rows`: the whole
//!   pinned tree yields 608 menu rows, 608 distinct keys, and preserves every
//!   row of the previous 504-row `Menu` table in `Target/Knowledge.redb`.
//! - `events_nested_type_literal_is_not_attributed_to_enclosing_service`: a
//!   nested object type literal inside a constructor/options parameter does not
//!   leak `onDid*` rows onto the enclosing class
//!   (`Fact::Member::Events::From`).
//!
//! ## Limits
//!
//! - Returns early without asserting when `Target/Knowledge.redb` is absent.
//! - Asserts membership only, not the service metadata or table order.
//! - The walk test uses a scratch tree of empty modules; it does not parse
//!   them.
//! - The helper-parameter test pins one file and one helper shape (a direct
//!   argument at the parameter's index); other helper shapes are not covered.
// Services: read from the redb Service table.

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

#[path = "Fact/Services.rs"]
pub mod Services;
#[path = "Fact/Scan.rs"]
pub mod Scan;
#[path = "Fact/Commands.rs"]
pub mod Commands;
#[path = "Fact/Consts.rs"]
pub mod Consts;
#[path = "Fact/Match.rs"]
pub mod Match;
#[path = "Fact/Menus.rs"]
pub mod Menus;
#[path = "Fact/Events.rs"]
pub mod Events;
