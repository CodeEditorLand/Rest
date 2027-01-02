//! # Test::Stage::Rewrite: the syntax transforms a compiled test module needs
//!
//! ## Contract
//!
//! - `Outputs(<Out>, <Outputs>, <Defines>) -> anyhow::Result<usize>`: for every
//!   output path relative to `<Out>` (a compiled test/helper or carried
//!   JavaScript test), reads the emitted JavaScript and runs `Realize::Fn::Fn`
//!   with a test context: `Bundled: false`, `Skip: true`, `SkipUI: true`, no
//!   contracts, substitutions, disables, sequential entries, fold rules,
//!   configure selections or drag selectors, and the caller's `Defines` (the
//!   active product fold rules from `Define::Rules::Fn`, scoped to
//!   `ProductFlavor`). That applies the same syntax/module-format transforms
//!   the product tree receives - side-effect `.css` import rewriting
//!   (`Strip::CSS`), `static { ... }` class self-reference rewriting
//!   (`StaticBlock`), the worker URL rewrite (`Rewrite::Resource::Worker`), the
//!   `node_modules` literal replacement, compile-time defines/folding and the
//!   dangling source-map guard - while injecting no product-only payload,
//!   program, webview, terminal or expose patch (`Skip: true` and empty product
//!   selections).
//! - `Fn(<Out>, <Compiled>) -> anyhow::Result<usize>`: compatibility form over
//!   `Stage::Compile::Compiled` with empty defines; `With_Defines(<Out>,
//!   <Compiled>, <Defines>)` is the same with explicit fold rules.
//! - `MUST` write a changed module back to its output and count it; an
//!   `Unchanged`/`NotOwned` result leaves the file alone.
//! - `MUST` refuse a rewrite that the test context owned but could not apply
//!   (`Outcome::Refused`): a CSS/static-block/worker/define refusal means the
//!   emitted module is not safe to load, so the stage fails rather than
//!   publishing it.
//! - Any compatibility rewrite of upstream VS Code functionality belongs in
//!   Rest's shared `Realize`/`Rewrite` pipeline, so product and test modules
//!   receive the same semantics. This leaf only calls that pipeline with the
//!   test context; it MUST NOT grow test-only source rewrites.
//!
//! ## Limits
//!
//! - Only compiled modules and carried JavaScript tests are rewritten; carried
//!   fixtures are not parsed.
//! - The product `Apply::Configured` pass has already run on the product tree
//!   before the test stage; this leaf does not re-run it, so product payloads
//!   are never injected into test modules.
//!
//! Because: test modules are compiled after the product transform pass, so
//! without this leaf a test's `import '../../browser/media/workbench.css'`
//! would remain a bare CSS import in the staged tree and fail to load in a
//! browser; and without the active fold rules a test importing a folded
//! platform export would disagree with the product module it imports.

/// Transform every output path with the active fold rules; returns the count
/// changed.
pub fn Outputs(
	Out: &str,

	Outputs: &[String],

	Defines: &[crate::Define::Rule::DefineRuleRow],
) -> anyhow::Result<usize> {
	let mut Rewritten = 0usize;

	for Output in Outputs {
		let Path = std::path::Path::new(Out).join(Output);

		let Module = Path.to_string_lossy().replace('\\', "/");

		let Text = std::fs::read_to_string(&Path).map_err(|Cause| {
			anyhow::anyhow!(
				"test rewrite: cannot read {}: {Cause}",
				Path.display()
			)
		})?;

		let Context = crate::Realize::Context::RealizeContextRow {
			Bundled: false,

			Configure: &[],

			Contracts: &[],

			Defines,

			Disable: &[],

			Drag: None,

			MapExists: std::path::Path::new(&format!("{Module}.map")).exists(),

			Sequential: &[],

			Services: &[],

			Skip: true,

			SkipUI: true,
		};

		match crate::Realize::Fn::Fn(&Module, &Text, &Context) {
			crate::Realize::Outcome::RealizeOutcomeEnum::Realized(Next) => {
				if Next != Text {
					Hosted::File::Writes::WriteChanged::Fn(&Path, &Next).map_err(
						|Cause| {
							anyhow::anyhow!(
								"test rewrite: cannot write {}: {Cause}",
								Path.display()
							)
						},
					)?;

					Rewritten += 1;
				}
			},

			crate::Realize::Outcome::RealizeOutcomeEnum::Unchanged
			| crate::Realize::Outcome::RealizeOutcomeEnum::NotOwned => {},

			crate::Realize::Outcome::RealizeOutcomeEnum::Refused(Reason) => {
				return Err(anyhow::anyhow!(
					"test rewrite: {Module}: {Reason}"
				));
			},
		}
	}

	Ok(Rewritten)
}

/// Transform every compiled module in the legacy four-field report.
pub fn Fn(
	Out: &str,

	Compiled: &[super::Compile::Compiled],
) -> anyhow::Result<usize> {
	let Targets: Vec<String> =
		Compiled.iter().map(|Each| Each.Output.clone()).collect();

	Outputs(Out, &Targets, &[])
}

/// Transform every compiled module with explicit fold rules.
pub fn With_Defines(
	Out: &str,

	Compiled: &[super::Compile::Compiled],

	Defines: &[crate::Define::Rule::DefineRuleRow],
) -> anyhow::Result<usize> {
	let Targets: Vec<String> =
		Compiled.iter().map(|Each| Each.Output.clone()).collect();

	Outputs(Out, &Targets, Defines)
}
