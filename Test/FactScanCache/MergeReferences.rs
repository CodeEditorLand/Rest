//! # Test::FactScanCache::MergeReferences: two-part merge keeps reference sets
//! and walk order
//!
//! ## Contract
//!
//! - `Merge::Fn` unions the two parts' reference file sets: a service's
//!   `Dependents` counts distinct referrers excluding its own module, and
//!   `Consumers` has one row per referrer with the derived context.
//! - The earliest walk-order mined hit supplies `Sample`; the motif count and
//!   distinct-module count cover both parts.
//!
//! ## Limits
//!
//! - Constructs `Partial::ScanPartial` values directly; the scratch scan path is
//!   covered by the other FactScanCache modules.

use LibraryRest::Fact::{
	Analysis::Mine::Hit::MineHitRow as Hit,
	Scan::{Merge, Partial},
};

#[test]
pub fn Fn() {

	let Declaring = String::from("vs/platform/terminal/common/terminal.ts");

	let First_Referrer =
		String::from("vs/platform/terminal/node/terminalProcess.ts");

	let Second_Referrer =
		String::from("vs/workbench/contrib/terminal/browser/terminalView.ts");

	let Service = Store::Contract::Service::Type {
		Dependents: 0,

		Derivation: String::from("test"),

		ID: String::from("terminalService"),

		Line: Some(10),

		Module: Declaring.clone(),

		Resolution: Store::Contract::Service::Resolution {
			Evidence: String::from("createDecorator('terminalService')"),

			Key: String::from("ID"),

			Mechanism: String::from("createDecorator"),

			Module: String::from(
				"vs/platform/instantiation/common/instantiation.ts",
			),
		},

		Side: String::from("both"),

		SourceSHA256: None,

		Symbol: String::from("ITerminalService"),

		Type: String::new(),
	};

	let mut First = Partial::ScanPartial::default();

	First.Module = Declaring.clone();

	First.Scanned = 1;

	First.Services.push(Service);

	First
		.References
		.push((String::from("ITerminalService"), Declaring.clone()));

	First
		.References
		.push((String::from("ITerminalService"), First_Referrer.clone()));

	First.Mined.push(Hit { Motif: String::from("sharedMotif"), Line: 10 });

	let mut Second = Partial::ScanPartial::default();

	Second.Module = String::from("vs/platform/terminal/common/second.ts");

	Second.Scanned = 1;

	Second
		.References
		.push((String::from("ITerminalService"), First_Referrer.clone()));

	Second
		.References
		.push((String::from("ITerminalService"), Second_Referrer.clone()));

	Second.Mined.push(Hit { Motif: String::from("sharedMotif"), Line: 20 });

	let Merged = Merge::Fn(vec![First, Second], &[]);

	assert_eq!(Merged.Scanned, 2);

	assert_eq!(Merged.Services.len(), 1);

	assert_eq!(Merged.Services[0].Dependents, 2);

	assert_eq!(Merged.Consumers.len(), 2);

	assert_eq!(Merged.Consumers[0].Module, First_Referrer);

	assert_eq!(Merged.Consumers[0].Context, "node");

	assert_eq!(
		Merged.Consumers[0].Service,

		"terminalService@vs/platform/terminal/common/terminal.ts"
	);

	assert_eq!(Merged.Consumers[0].Symbol, "ITerminalService");

	assert_eq!(Merged.Consumers[1].Module, Second_Referrer);

	assert_eq!(Merged.Consumers[1].Context, "browser/common");

	assert_eq!(
		Merged.Consumers[1].Service,

		"terminalService@vs/platform/terminal/common/terminal.ts"
	);

	assert_eq!(Merged.Consumers[1].Symbol, "ITerminalService");

	assert_eq!(Merged.Mined.len(), 1);

	assert_eq!(Merged.Mined[0].Motif, "sharedMotif");

	assert_eq!(Merged.Mined[0].Count, 2);

	assert_eq!(Merged.Mined[0].Modules, 2);

	assert_eq!(
		Merged.Mined[0].Sample,

		"vs/platform/terminal/common/terminal.ts:10"
	);
}
