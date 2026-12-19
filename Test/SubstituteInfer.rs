//! # Test::SubstituteInfer: the contract is checked against the modules
//!
//! ## What this is
//!
//! The export surface `Substitute::Infer::Fn` reads from real TypeScript, and
//! the four ways `Verify` refuses a contract whose names are not there.
//!
//! ## Why it exists
//!
//! The failure this replaces is silent: a re-export naming a symbol the
//! provider no longer exports is valid JavaScript, resolves to `undefined`,
//! and is discovered at run time. Each test below is one shape of that
//! failure made loud at compile time.
//!
//! ## What it refuses
//!
//! - A surface assertion on one name: the whole set is compared, so an extra
//!   export is as visible as a missing one.
//! - A type export counted as a value: `export type` lands in `Types` and the
//!   value set stays empty.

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
fn Set(Each:&[&str]) -> std::collections::BTreeSet<String> {
	Each.iter().map(|Each| Each.to_string()).collect()
}

/// The Electron IPC contract.
fn Electron() -> Substitute::Type::Substitution {
	Substitute::Contract::ElectronIPCMainProcessService()
}

#[test]
fn NamedFunctionIsVisible() {
	let Each = Surface("export function A() {}\n");

	assert_eq!(Each.Names, Set(&["A"]));

	assert!(Each.Types.is_empty());

	assert!(!Each.Default);

	assert!(!Each.Opaque);
}

#[test]
fn ConstAndClassAreVisible() {
	let Each = Surface("export const B = 1;\nexport class C {}\n");

	assert_eq!(Each.Names, Set(&["B", "C"]));
}

#[test]
fn TypeAliasIsNotAValue() {
	let Each = Surface("export type T = string;\n");

	assert!(Each.Names.is_empty());

	assert_eq!(Each.Types, Set(&["T"]));
}

#[test]
fn ReExportSpecifiersAreVisible() {
	let Each = Surface("export { X, Y as Z } from \"./m.js\";\n");

	assert_eq!(Each.Names, Set(&["X", "Z"]));
}

#[test]
fn ExportStarIsOpaque() {
	let Each = Surface("export * from \"./m.js\";\n");

	assert!(Each.Opaque);
}

#[test]
fn DefaultIsRecorded() {
	let Each = Surface("export default class {}\n");

	assert!(Each.Default);
}

#[test]
fn ParseErrorIsRefused() {
	let Outcome = Substitute::Infer::Fn("export {", "Module.ts");

	assert!(Outcome.is_err());
}

#[test]
fn MatchingContractVerifies() {
	let Original = Surface("export class ElectronIPCMainProcessService {}\n");

	let Provider = Surface("export class TauriMainProcessService {}\n");

	assert_eq!(
		Substitute::Infer::Verify(&Electron(), &Original, &Provider),
		Vec::new()
	);
}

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
