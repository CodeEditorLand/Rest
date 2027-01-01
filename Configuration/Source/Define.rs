//! # Define: an imported export becomes a literal at every read
//!
//! ## Contract
//!
//! - `Rule::DefineRuleRow`: one fold rule (`Source`, `Export`, `Member`,
//!   `Object`, `Global`, `Literal`); an empty selector field means the rule
//!   does not apply to that form.
//! - `Fn::Fn(<Text>, <Path>, &[Rule::DefineRuleRow]) -> Result<Option<String>,
//!   Vec<String>>`: substitutes matching import, member and global reads with
//!   their literals, then folds constant-tested branches and expressions;
//!   `Ok(None)` when the rule list is empty or no rule owns the module.
//! - `Rules::Fn(&Path, Option<&str>) -> Result<Vec<Rule::DefineRuleRow>,
//!   String>`: builds fold rules from the store's `Freeze` rows (`Platform`,
//!   `Define`, `Product`, `Folder`), scoped to one variant when given,
//!   normalised to the import tail and sorted/deduplicated.
//! - `Variant::Fn() -> Option<String>`: reads `ProductFlavor` from the
//!   environment, treating an empty value as absent.
//! - `MUST` substitute a reference only when `oxc_semantic` resolves it to the
//!   rule-bound symbol, or it is an unresolved global a rule names; a shadowed
//!   local of the same spelling stays as written.
//! - `MUST` remove an import only when every specifier matched a rule and no
//!   bound name is used where a literal cannot stand (export specifier or
//!   assignment target) (mechanism:
//!   `Rewriting::Replacer::RewritingReplacer.Unhandled`).
//! - Refuses parse, semantic or patch failures as `Err` diagnostics, never a
//!   half edit (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `Literal` is inserted verbatim and is not validated; an empty literal
//!   substitutes the empty string.
//! - Receiver rules match exact source text and property name; global rules
//!   apply only to unresolved references.
//! - `Rules` returns no rules when the store file is absent and ignores row
//!   kinds other than `Platform`, `Define`, `Product` and `Folder`.
//!
//! Because: a build variant already knows platform, product and folder facts,
//! so the `(module, export) -> literal` table is the caller's product policy
//! and the compiler holds no values of its own.

/// One fold rule: an export of one module becomes a literal at every read.
pub mod Rule;

/// Substitute the matching imports, then fold the boolean branches.
pub mod Fn;

/// The variant the build is for: `ProductFlavor` when set, else `None`.
pub mod Variant;

/// Build fold rules from the store's `Freeze` rows.
pub mod Rules;

/// Fold constant-tested branches and constant expressions.
pub mod Folding;

/// Substitute rule-bound references and remove owned imports.
pub mod Rewriting;
