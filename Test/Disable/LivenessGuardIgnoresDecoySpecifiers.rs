//! # Disable::LivenessGuardIgnoresDecoySpecifiers: import edges come from the OXC AST
//!
//! ## Contract
//!
//! - Specifier-shaped text in a string literal or a comment is not an import
//!   edge, so it does not keep a candidate module alive.
//! - A reformatted multi-line static import is still an import edge.

#[test]
pub fn Fn() {

	let Root = std::env::temp_dir()
		.join(format!("land-disable-liveness-decoy-{}", std::process::id()));

	let _ = std::fs::remove_dir_all(&Root);

	let Directory = Root.join("vs").join("fixture");

	std::fs::create_dir_all(&Directory).expect("fixture dir");

	std::fs::write(Directory.join("target.js"), "export const x = 1;\n")
		.expect("target");

	std::fs::write(
		Directory.join("decoy.js"),

		"const text = \"import { x } from './target.js'; require('./target.js');\";\n\
		 // import { x } from './target.js';\n\
		 export const y = text;\n",
	)
	.expect("decoy");

	std::fs::write(Directory.join("wrapped.js"), "export const w = 1;\n")
		.expect("wrapped");

	std::fs::write(
		Directory.join("importer.js"),

		"import {\n\tw,\n} from \"./wrapped.js\";\n\
		 export const y = w;\n",
	)
	.expect("importer");

	let Candidate = |Compiled:&str| {
		Liveness::Candidate {
			Compiled:String::from(Compiled),

			Disposition:String::from("Candidate"),

			Reason:String::from("graph-unreachable"),
		}
	};

	let Rows = vec![
		Candidate("vs/fixture/target.js"),

		Candidate("vs/fixture/wrapped.js"),

		Candidate("vs/fixture/decoy.js"),

		Candidate("vs/fixture/importer.js"),
	];

	let Verdicts = Liveness::Guard(&Root, &Rows, &[]);

	let Verdict = |Module:&str| {
		Verdicts
			.iter()
			.find(|Each| Each.Module == Module)
			.unwrap_or_else(|| panic!("missing verdict {Module}"))
	};

	assert_eq!(
		Verdict("vs/fixture/target.js").Reason,

		"graph-unreachable-no-importer",

		"string and comment decoys do not create an import edge"
	);

	assert_eq!(Verdict("vs/fixture/target.js").Disposition, "rust");

	assert_eq!(
		Verdict("vs/fixture/wrapped.js").Reason,

		"imported-by:vs/fixture/importer.js",

		"a reformatted multi-line static import is still an import edge"
	);

	let _ = std::fs::remove_dir_all(&Root);
}

use LibraryRest::Disable::Liveness;
