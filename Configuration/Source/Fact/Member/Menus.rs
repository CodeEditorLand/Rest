//! # Fact::Member::Menus: the menu items the source appends
//!
//! ## Contract
//!
//! - Declares the leaves: `Property` (one named static property's value),
//!   `Source` (an expression's trimmed source text), `Text` (a string literal
//!   or its source text) and `Command` (a command value resolved through the
//!   constant table).
//! - `Fn(<Text>, &Program, &BBTreeMap) -> Vec<Store::Inventory::Menu::Type>`: walks every
//!   call whose callee's last name is `appendMenuItem` or `appendMenuItems` and
//!   records one row per appended item in source order, with `Command`,
//!   `Group`, `When` and the call's 1-based `Line`.
//! - `appendMenuItem(menuId, item)` reads the object at argument 1: `command`
//!   (string literal, or identifier/member through `Consts` when known, else
//!   the trimmed source text), `group` and `when` (string literal value, else
//!   trimmed source text).
//! - `appendMenuItems(items)` reads the array argument (argument 1 when the
//!   call passes a menu id first, otherwise argument 0) and for every object
//!   element reads its `item` object's `command`, `group` and `when`, one row
//!   per element at the call's line.
//! - `MUST` refuse an element whose `item` or `command` is missing or resolves
//!   to an empty string, by skipping it (mechanism: `let Some`/`continue`).
//! - `MUST` keep source order: `appendMenuItem` rows in visit order and array
//!   elements in array order (mechanism: ordered push).
//!
//! ## Limits
//!
//! - `Module` is left empty; `Fact::Scan::Collect` fills it from the file.
//! - Array arguments that are not array literals (a variable, a call such as
//!   `.map(...)`) yield no rows; submenu-only elements have no `command` and
//!   are skipped.
//! - Only static identifier object keys are read; computed keys and spreads are
//!   skipped.
//! - Parse failures are the caller's (`Fact::Scan`) responsibility.
//!
//! Cohesive mechanism: `Fields`, `Fields_Of`, `Collector` and its visit are one
//! collector - the visit reads each call shape and `Fields_Of` decodes the
//! item object once.
//!
//! Because: the menu item array form passes an array at argument 0 rather than
//! an object at argument 1, so the generic `1.command` matcher cannot read it;
//! this collector owns both call shapes in one place.

pub mod Collector;

pub mod Command;

pub mod Fields;

pub mod Fields_Of;

pub mod Fn;

pub mod Property;

pub mod Source;

pub mod Text;
