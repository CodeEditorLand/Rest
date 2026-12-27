//! # Test::Stage::Rewrite: the syntax transforms a compiled test module needs
//!
//! ## Contract
//!
//! - `Fn(<Out>, <Compiled>) -> anyhow::Result<usize>`: for every module in
//!   `Compile::Report::Compiled`, reads the emitted JavaScript from
//!   `<Out>/<output>` and runs `Realize::Fn::Fn` with a test-only context:
//!   `Bundled: false`, `Skip: true`, `SkipUI: true`, no contracts,
//!   substitutions, disables, sequential entries, fold rules, configure
//!   selections or drag selectors. That applies the same syntax/module-format
//!   transforms the product tree receives — side-effect `.css` import rewriting
//!   (`Strip::CSS`), `static { ... }` class self-reference rewriting
//!   (`StaticBlock`), the worker URL rewrite (`Rewrite::Resource::Worker`), the
//!   `node_modules` literal replacement and the dangling source-map guard —
//!   while injecting no product-only payload, program, webview, terminal or
//!   expose patch (mechanism: `Skip: true` and empty product selections).
//! - `MUST` write a changed module back to its output and count it; an
//!   `Unchanged`/`NotOwned` result leaves the file alone.
//! - `MUST` refuse a rewrite that the test-only context owned but could not
//!   apply (`Outcome::Refused`): a CSS/static-block/worker rewrite refusal
//!   means the emitted module is not safe to load, so the stage fails rather
//!   than publishing it (mechanism: `anyhow::Result` and the `Refused` arm).
//! - Any compatibility rewrite of upstream VS Code functionality belongs in
//!   Rest's shared `Realize`/`Rewrite` pipeline, so product and test modules
//!   receive the same semantics. This leaf only calls that pipeline with the
//!   test context; it MUST NOT grow test-only source rewrites.
//! - Refuses a read or write failure as `Err` naming the module.
//!
//! ## Limits
//!
//! - Only compiled modules are rewritten; carried fixtures are not parsed.
//! - The product `Apply::Configured` pass has already run on the product tree
//!   before the test stage; this leaf does not re-run it, so product payloads
//!   are never injected into test modules.
//!
//! Because: test modules are compiled after the product transform pass, so
//! without this leaf a test's `import '../../browser/media/workbench.css'`
//! would remain a bare CSS import in the staged tree and fail to load in a
//! browser.

/// Transform every compiled test-stage module and return how many changed.
pub fn Fn(
	Out:&str,

	Compiled:&[super::Compile::Compiled],
) -> anyhow::Result<usize> {
	let mut Rewritten = 0usize;

	for Each in Compiled {
		let Path = std::path::Path::new(Out).join(&Each.Output);

		let Module = Path.to_string_lossy().replace('\\', "/");

		let Text = std::fs::read_to_string(&Path).map_err(|Cause| {
			anyhow::anyhow!(
				"test rewrite: cannot read {}: {Cause}",
				Path.display()
			)
		})?;

		let MapExists = std::path::Path::new(&format!("{Module}.map")).exists();

		let Context = crate::Realize::Context::Struct {
			Bundled:false,

			Configure:&[],

			Contracts:&[],

			Defines:&[],

			Disable:&[],

			Drag:None,

			MapExists,

			Sequential:&[],

			Services:&[],

			Skip:true,

			SkipUI:true,
		};

		match crate::Realize::Fn::Fn(&Module, &Text, &Context) {
			crate::Realize::Outcome::Enum::Realized(Next) => {
				if Next != Text {
					std::fs::write(&Path, &Next).map_err(|Cause| {
						anyhow::anyhow!(
							"test rewrite: cannot write {}: {Cause}",
							Path.display()
						)
					})?;

					Rewritten += 1;
				}
			},

			crate::Realize::Outcome::Enum::Unchanged
			| crate::Realize::Outcome::Enum::NotOwned => {},

			crate::Realize::Outcome::Enum::Refused(Reason) => {
				return Err(anyhow::anyhow!(
					"test rewrite: {Module}: {Reason}"
				));
			},
		}
	}

	Ok(Rewritten)
}
