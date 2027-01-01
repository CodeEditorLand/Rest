//! # Fact::Analysis::Match: one generic matcher over the declared fact kinds
//!
//! ## Contract
//!
//! - `Hit`: one matched fact: `ID` (fact kind), `Key`, `Line`, `Target`,
//!   `Service`, `Interface`, `Props`, `Call_Line` and `Symbol`.
//! - `Entry::From(<Text>, &Program, &[Store::Knowledge::FactKind::Type]) ->
//!   Vec<Hit::MatchHit>`: runs every declared kind over one parsed program with
//!   an empty enum table.
//! - `Entry::From_With(<Text>, &Program, &[Store::Knowledge::FactKind::Type],
//!   &BBTreeMap) -> Vec<Hit::MatchHit>`: the same with an external key table
//!   (`Enum.Member -> value`) preloaded into the constant map.
//! - `MUST` match only rows whose `Claimed` is true, whose `Node` matches,
//!   whose `Callee` list contains the callee name, and whose `Form` matches the
//!   callee form (mechanism: `Find`/`Form::Fn`).
//! - Refuses a kind whose node or callee does not match with no hit (mechanism:
//!   `Option`/`match`); a non-numeric argument position falls back to index 0
//!   rather than refusing the row.
//! - `MUST` resolve a key that is a parameter of a same-file top-level helper
//!   function through that function's same-file call sites: when `Key` yields
//!   `None` and `Extract::Key::Identifier::Fn` names a parameter of the
//!   enclosing top-level function, one hit is emitted per call site with `Key`
//!   resolved from the call's argument at the parameter's index and
//!   `Line`/`Call_Line` set to the call site line (mechanism: `Helpers_Of`
//!   pre-pass, `Site` table and `Collector::visit_function`).
//!
//! ## Limits
//!
//! - Only `CallExpression` and `VariableDeclarator` nodes are matched.
//! - A hit with an empty key is dropped; object-literal properties are read
//!   from the argument at the numeric index.
//! - Helper-parameter resolution covers same-file top-level
//!   `FunctionDeclaration`s only: no cross-file helper calls, no nested
//!   functions, no forwarding of a parameter through another call or object
//!   field, and one level only. Helper call arguments resolve from string
//!   literals and the supplied enum table (`Enums`), not from file-local
//!   variables.
//!
//! Cohesive mechanism: `From`, `From_With`, `Site`, `Helpers`,
//! `Site_Collector`, `Helpers_Of` and `Collector` are one matcher: the visitor
//! owns the helper pre-pass and the constant table it resolves keys through.
//!
//! Because: key extraction and target text live in `Extract` and `Target`, so
//! this module is only the selection and the visitor that emits hits.

pub mod Callee;

pub mod Collector;

pub mod Entry;

pub mod Extract;

pub mod Form;

pub mod Helper;

pub mod Hit;

pub mod Target;
