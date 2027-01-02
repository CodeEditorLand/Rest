//! # Test::Server::Product::ProductResolvesDeclaredSelectionsAndFreezeContracts: `Server::Product::Fn::Fn` resolves the declared contracts, disabled subjects and sequential selections, and a `Substitute` Freeze row selects its contract

/// `Server::Product::Fn::Fn` resolves the declared contracts, disabled subjects
/// and sequential selections, and a `Substitute` Freeze row selects its
/// contract.
#[test]
pub fn Fn() {
	let Temp = tempfile::tempdir().expect("tempdir");

	let Store_Path = Temp.path().join("Knowledge.redb");

	let _Serial = TestSupport::Serial::Fn();

	let Store_Text = Store_Path.to_string_lossy().to_string();

	let Store_Guard =
		TestSupport::Environment::Set::Fn("LAND_STORE", Some(Store_Text.as_str()));

	let Flavor_Guard =
		TestSupport::Environment::Set::Fn("ProductFlavor", Some("test"));

	let mut Row = Store::Build::Freeze::Type {
		Derivation:"test".to_string(),

		Digest:String::new(),

		ID:"test/Substitute/vs/platform/telemetry/common/telemetryService.js/Rest.TelemetryService".to_string(),

		Key:"Rest.TelemetryService".to_string(),

		Kind:"Substitute".to_string(),

		Target:"vs/platform/telemetry/common/telemetryService.js".to_string(),

		Value:"true".to_string(),

		Variant:"test".to_string(),
	};

	Row.Digest = Store::Build::Freeze::Digest_For::Fn(&Row);

	Store::Build::Freeze::Write(&Store_Path, &[Row]).expect("write freeze");

	let Out = Temp.path().join("out");

	std::fs::create_dir_all(&Out).expect("out dir");

	let Product = LibraryRest::Server::Product::Fn::Fn(&Out, false, false);

	drop(Store_Guard);

	drop(Flavor_Guard);

	assert!(
		Product
			.Contracts
			.iter()
			.any(|Each| { Each.Identity == "Rest.TelemetryService" }),
		"the Substitute Freeze row selects its contract"
	);

	assert_eq!(
		Product.Contracts.len(),
		1,
		"only the explicit Substitute Freeze contract is selected"
	);

	let Retained_Issue_Modules = [
		"workbench/contrib/issue/browser/issue.contribution.js",
		"workbench/contrib/issue/electron-browser/issue.contribution.js",
	];

	assert!(
		Product.Disabled.iter().all(|Each| {
			!Retained_Issue_Modules.contains(&Each.Module.as_str())
		}),
		"the issue contribution modules stay compiled: they register IWorkbenchIssueService"
	);

	let Expected_Disabled: Vec<
		LibraryRest::Disable::Selection::DisableSelectionRow,
	> = LibraryRest::Disable::Witness::Fn()
		.into_iter()
		.filter(|Each| !Retained_Issue_Modules.contains(&Each.Module.as_str()))
		.collect();

	assert_eq!(
		Product.Disabled, Expected_Disabled,
		"the product declares the Disable witness allowlist without the retained issue contributions"
	);

	assert_eq!(
		Product.Sequential_Selections,
		LibraryRest::Sequential::Witness::Fn(),
		"the product declares the Sequential witness allowlist"
	);

	assert_eq!(
		Product.Configure_Selections,
		LibraryRest::Configure::Witness::Fn(),
		"with no Configure Freeze row the product falls back to the declared editContext witness"
	);
}

use std::path::{Path, PathBuf};

use crate::Support::{
	Fixture::SupportFixtureRow as Fixture,
	Write::Fn as Write,
};
