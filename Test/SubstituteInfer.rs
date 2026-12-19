//! # Test::SubstituteInfer: the contract is checked against the modules
//!
//! ## Contract
//!
//! - `Substitute::Infer::Fn(<Text>, <FilePath>) -> Result<Surface, Vec<String>>`:
//!   a named function, const and class export appear in `Names`; an
//!   `export type` lands in `Types` with `Names` empty; re-export specifiers
//!   appear under their exported names; `export *` sets `Opaque`; `export
//!   default` sets `Default`; a parse error returns `Err`.
//! - `Substitute::Infer::Verify(<Contract>, <Original>, <Provider>) -> Vec<Gap>`:
//!   a contract whose names exist on both sides verifies with no gaps; an
//!   absent provider export, original export or required default yields a
//!   `Gap` with `Resolution::Absent`.
//! - Refuses to call an open surface absent: with `export *` a missing name
//!   yields `Resolution::Unresolved`, while a missing required default stays
//!   `Absent` (mechanism: `Resolution` match).
//! - `MUST` compare the whole name set, so an extra export is as visible as a
//!   missing one (mechanism: `assert_eq!` against `Set`).
//!
//! ## Limits
//!
//! - Fixtures are single synthetic modules; conditional exports,
//!   `module.exports` and cross-file re-export resolution are not exercised.
//! - Does not check contracts against the pinned upstream tree; the
//!   `Substitute` suite owns that witness.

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

use Rest::Substitute;

/// A surface from a TypeScript module.
fn Surface(Text:&str) -> Substitute::Infer::Surface {
	Substitute::Infer::Fn(Text, "Module.ts").expect("the fixture parses")
}

/// A set of export names.
fn Set(Each:&[&str]) -> bbtree::unsync::BBTreeSet<String> {
	Each.iter().map(|Each| Each.to_string()).collect()
}

/// The Electron IPC contract.
fn Electron() -> Substitute::Type::Substitution {
	Substitute::Contract::ElectronIPCMainProcessService()
}

/// A named function export appears in `Names` and leaves `Types`, `Default`
/// and `Opaque` empty.
#[test]
fn NamedFunctionIsVisible() {
	let Each = Surface("export function A() {}\n");

	assert_eq!(Each.Names, Set(&["A"]));

	assert!(Each.Types.is_empty());

	assert!(!Each.Default);

	assert!(!Each.Opaque);
}

/// Const and class exports appear in `Names`.
#[test]
fn ConstAndClassAreVisible() {
	let Each = Surface("export const B = 1;\nexport class C {}\n");

	assert_eq!(Each.Names, Set(&["B", "C"]));
}

/// A type alias lands in `Types` and not in `Names`.
#[test]
fn TypeAliasIsNotAValue() {
	let Each = Surface("export type T = string;\n");

	assert!(Each.Names.is_empty());

	assert_eq!(Each.Types, Set(&["T"]));
}

/// Re-export specifiers appear under their exported names, including aliases.
#[test]
fn ReExportSpecifiersAreVisible() {
	let Each = Surface("export { X, Y as Z } from \"./m.js\";\n");

	assert_eq!(Each.Names, Set(&["X", "Z"]));
}

/// `export *` marks the surface `Opaque`.
#[test]
fn ExportStarIsOpaque() {
	let Each = Surface("export * from \"./m.js\";\n");

	assert!(Each.Opaque);
}

/// An anonymous default export sets `Default`.
#[test]
fn DefaultIsRecorded() {
	let Each = Surface("export default class {}\n");

	assert!(Each.Default);
}

/// A module that does not parse returns `Err`.
#[test]
fn ParseErrorIsRefused() {
	let Outcome = Substitute::Infer::Fn("export {", "Module.ts");

	assert!(Outcome.is_err());
}

/// A contract whose names exist on both sides yields no gaps.
#[test]
fn MatchingContractVerifies() {
	let Original = Surface("export class ElectronIPCMainProcessService {}\n");

	let Provider = Surface("export class TauriMainProcessService {}\n");

	assert_eq!(
		Substitute::Infer::Verify(&Electron(), &Original, &Provider),
		Vec::new()
	);
}

/// A provider missing the required name yields an `Absent` gap on `Provider`.
#[test]
fn AbsentProviderExportIsRefused() {
	let Original = Surface("export class ElectronIPCMainProcessService {}\n");

	let Provider = Surface("export class SomethingElse {}\n");

	assert_eq!(
		Substitute::Infer::Verify(&Electron(), &Original, &Provider),
		vec![Substitute::Infer::Gap {
			Side:"Provider",

			Name:"TauriMainProcessService".to_string(),

			Resolution:Substitute::Infer::Resolution::Absent,
		}]
	);
}

/// An original module missing the required name yields an `Absent` gap on
/// `Original`.
#[test]
fn AbsentOriginalExportIsRefused() {
	let Original = Surface("export class Renamed {}\n");

	let Provider = Surface("export class TauriMainProcessService {}\n");

	assert_eq!(
		Substitute::Infer::Verify(&Electron(), &Original, &Provider),
		vec![Substitute::Infer::Gap {
			Side:"Original",

			Name:"ElectronIPCMainProcessService".to_string(),

			Resolution:Substitute::Infer::Resolution::Absent,
		}]
	);
}

/// A provider missing the required default yields an `Absent` `default` gap.
#[test]
fn AbsentDefaultIsRefused() {
	let Original = Surface("export class SharedProcessService {}\n");

	let Provider = Surface("export class SharedProcessService {}\n");

	assert_eq!(
		Substitute::Infer::Verify(
			&Substitute::Contract::SharedProcessService(),
			&Original,
			&Provider,
		),
		vec![Substitute::Infer::Gap {
			Side:"Provider",

			Name:"default".to_string(),

			Resolution:Substitute::Infer::Resolution::Absent,
		}]
	);
}

/// An open provider surface leaves a missing name `Unresolved`.
#[test]
fn OpaqueProviderLeavesTheNameUnresolved() {
	let Original = Surface("export class ElectronIPCMainProcessService {}\n");

	let Provider = Surface("export * from \"./m.js\";\n");

	assert_eq!(
		Substitute::Infer::Verify(&Electron(), &Original, &Provider),
		vec![Substitute::Infer::Gap {
			Side:"Provider",

			Name:"TauriMainProcessService".to_string(),

			Resolution:Substitute::Infer::Resolution::Unresolved,
		}],
		"an open surface cannot prove a name absent, but it does not \
		 establish it"
	);
}

/// An open provider surface reports the required name `Unresolved` and the
/// default `Absent`.
#[test]
fn OpaqueProviderDoesNotForwardDefault() {
	let Original = Surface("export class SharedProcessService {}\n");

	let Provider = Surface("export * from \"./m.js\";\n");

	assert_eq!(
		Substitute::Infer::Verify(
			&Substitute::Contract::SharedProcessService(),
			&Original,
			&Provider,
		),
		vec![
			Substitute::Infer::Gap {
				Side:"Provider",

				Name:"SharedProcessService".to_string(),

				Resolution:Substitute::Infer::Resolution::Unresolved,
			},
			Substitute::Infer::Gap {
				Side:"Provider",

				Name:"default".to_string(),

				Resolution:Substitute::Infer::Resolution::Absent,
			},
		],
		"`export *` never forwards the default export"
	);
}
