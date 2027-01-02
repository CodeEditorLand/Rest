//! # Test::Rewrite::Program::Enablement::EnablementProgramLandsInBothMethods: the enablement program lands in both `store` and `remove` methods and a second run is `AlreadyPresent`

/// The enablement program lands in both `store` and `remove` methods and a
/// second run is `AlreadyPresent`.
#[test]
pub fn Fn() {
	let Out = match Rewrite::Shapes::Program::Fn(
		concat!(
			"export class AbstractStorageService extends Disposable {\n",

			"	store(key, value, scope, target, external = false) {\n",

			"		return Promise.resolve();\n",

			"	}\n",

			"	remove(key, scope, external = false) {\n",

			"		return Promise.resolve();\n",

			"	}\n",

			"	get(key, scope, fallbackValue) {\n",

			"		return this.getStorage(scope)?.get(key, fallbackValue);\n",

			"	}\n",

			"	getBoolean(key, scope, fallbackValue) {\n",

			"		return this.getStorage(scope)?.getBoolean(key, fallbackValue);\n",

			"	}\n",

			"	getNumber(key, scope, fallbackValue) {\n",

			"		return this.getStorage(scope)?.getNumber(key, fallbackValue);\n",

			"	}\n",

			"	getObject(key, scope, fallbackValue) {\n",

			"		return this.getStorage(scope)?.getObject(key, fallbackValue);\n",

			"	}\n",

			"}\n",
		),

		Rewrite::Shapes::Program::Marker::Enablement_Marker::Const,

		Rewrite::Shapes::Program::Enablement::Enablement::Fn(),
	) {
		Rewrite::Shapes::Program::Contract::Outcome::ContractOutcomeEnumType::Rewritten(Each) => {
			Each
		},

		Other => {
			Compositional::Panicked!("expected a rewrite, got {:?}", Other);
		},
	};

	assert_eq!(Out.matches("extensions:setDisabled").count(), 2);

	assert_eq!(
		Rewrite::Shapes::Program::Fn(
			&Out,

			Rewrite::Shapes::Program::Marker::Enablement_Marker::Const,

			Rewrite::Shapes::Program::Enablement::Enablement::Fn()
		),

		Rewrite::Shapes::Program::Contract::Outcome::ContractOutcomeEnumType::AlreadyPresent
	);
}

use LibraryRest::Rewrite;

use crate::Support::{
	Source::Const as Source,
	Worker::Const as Worker,
	WorkerModule::Const as WorkerModule,
};
