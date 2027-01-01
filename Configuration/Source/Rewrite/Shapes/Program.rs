//! # Rewrite::Shapes::Program: typed programs placed by AST shape
//!
//! ## Contract
//!
//! - `Fn(Text: &str, Marker: &str, Steps: &[Step]) -> Outcome`: parses `<Text>`
//!   as a module, locates each step's `Find` shape and applies its `Place` edit
//!   through `Patch::Fn::Fn`.
//! - `Apply(Module: &str, Text: &str, Drag: Option<&Drag::Selectors>) ->
//!   Option<Effect>`: applies the `Checkpoint`, `Enablement`, `Configuration`
//!   or `Drag` set whose module suffix matches `<Module>`; `None` when no set
//!   owns it. The `Drag` set is rendered with the selector lists `Drag`
//!   supplies (empty when `None`).
//! - `Apply_Boot(Text: &str) -> Effect`: applies the `Boot` program set.
//! - The boot/enablement `__LAND_HOST_INVOKE__` placeholder resolves through
//!   the active `HostTemplate` `Invoke` binding, the bridge-installed
//!   `globalThis.__LAND_HOST__?.Invoke`; no Tauri global is hardcoded.
//! - `Boot()`, `Checkpoint()`, `Enablement()`, `Drag() -> &'static [Step]`: the
//!   program tables.
//! - `Fn(Text, Marker, Steps) -> Outcome`: applies a program set verbatim;
//!   `Fn_Values(Text, Marker, Steps, Values) -> Outcome` renders `Values` into
//!   each step's program first.
//! - `MUST` match each step's shape exactly once: zero hits is `Absent`, more
//!   than one is `Ambiguous` (mechanism: `Hits.len()` match).
//! - Refuses a module that does not parse, or a `Patch::Fn::Fn` refusal, as
//!   `Outcome::Refused` (mechanism: `Result`/`match`).
//! - Refuses a second application with `Outcome::AlreadyPresent` when a
//!   non-empty marker is already present (mechanism: `Text.contains`).
//! - Render helpers (`Render`, `Render_Program`, `Worker_*_Bootstrap`,
//!   `Sequential_Loader_For`, `Icon_*`, `OutputFolder_*`,
//!   `Substitute_Re_Export_*`, `Loader_Base_URL_For`, `Worker_URL_For`)
//!   substitute placeholders in the included `.ts` programs, including module
//!   fragments with top-level `await` or `import.meta`.
//! - Each program is read from the live payload directory
//!   (`RestPayloadDir/Program/<Path>.js`) when a watch session wrote it there,
//!   else the compile-time embedded copy (mechanism: `Live_Compiled`).
//!
//! ## Limits
//!
//! - A step's shape is matched by the node kinds in `Find` only; it does not
//!   check surrounding context beyond the shape.
//! - `Apply` matches a module by suffix only; it does not verify the module's
//!   directory.
//! - The marker text is part of the inserted program; `Fn` only checks for it
//!   and does not prepend it.
//! - Render helpers splice identifier values as expression text and escape
//!   string/template/regex values for their literal context; they do not
//!   validate that a spliced expression fits its position.
//!
//! Cohesive mechanism: the program tables, `Find`/`Place`/`Step`, `Fn` and the
//! render helpers share one compiled-program include table and one AST
//! matcher; splitting would separate a program from the shape that places it.
//!
//! Because: the workbench patches are JavaScript programs and emitted shapes;
//! a program belongs in a `.ts` file and a match belongs to the AST the
//! compiler already has.

pub mod Contract;

pub mod Marker;

pub mod Boot;

pub mod Checkpoint;

pub mod Enablement;

pub mod Configure;

pub mod Worker;

pub mod Render;

pub mod Substitute;

pub mod Match;

pub mod Apply;

pub mod Macro;

/// Apply one program set to a module.
pub fn Fn(Text: &str, Marker: &str, Steps: &[Step]) -> Outcome {
	Fn_Values(Text, Marker, Steps, &[])
}

use Syntactic::{
	Text::Patch,
	TypeScript::{
		Oxc::{
			Allocator,
			Ast::ast::{
				ArrayPatternElement,
				BindingPattern,
				CallExpression,
				Expression,
				ExpressionStatement,
				MemberExpression,
				NewExpression,
				ObjectPattern,
				VariableDeclaration,
			},
			SourceType,
		},
		Traverse::{Visit, walk},
	},
};
pub(crate) use Macro::Program;

use crate::Rewrite::Shapes::Program::{
	Apply::Fn_Values::Fn as Fn_Values,
	Contract::{
		Outcome::ContractOutcomeEnumType as Outcome,
		Step::ContractStepRow as Step,
	},
};
