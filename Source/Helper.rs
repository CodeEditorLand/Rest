//! # Helper: the runtime helpers the emitter imports
//!
//! ## What this is
//!
//! The four helper modules OXC emits imports for - `decorate`, `decorateParam`,
//! `decorateMetadata`, `usingCtx` - written into the output tree once per run,
//! under `_oxc_helpers/`.
//!
//! ## Why it exists
//!
//! OXC compiles legacy decorators by calling helper functions and importing
//! them from `@oxc-project/runtime`; its inline mode is `unreachable!` in every
//! available version, and that package exists in no `node_modules` here. So a
//! quarter of the emitted tree imported a module nobody provides.
//!
//! The call convention is not guessed - it is read off the emitter's own
//! output:
//!
//! ```js
//! Service = _decorate([sealed, _decorateParam(0, Inject())], Service);
//! ```
//!
//! A two-argument `_decorate` and a `_decorateParam(index, decorator)` that
//! returns a thunk. Those are the classic TypeScript emit helpers, which is
//! what these implementations are.
//!
//! ## What it refuses
//!
//! - A silent substitution: the modules are written beside the output and the
//!   emitted specifiers are rewritten to point at them, so a missing helper is
//!   a resolution error rather than a silently dead import.
//! - A partial set: all four are written, whether or not a given tree uses
//!   them.

use std::path::Path;

/// The directory the helpers are written into, at the output root.
pub const DIRECTORY:&str = "_oxc_helpers";

/// The helpers the emitter can import.
pub const NAMES:[&str; 4] =
	["decorate", "decorateParam", "decorateMetadata", "usingCtx"];

/// Write every helper module below `Root`.
pub fn Write(Root:&Path) -> std::io::Result<()> {
	let Directory = Root.join(DIRECTORY);

	std::fs::create_dir_all(&Directory)?;

	for (Name, Source) in NAMES.iter().zip(SOURCE.iter()) {
		std::fs::write(Directory.join(format!("{}.js", Name)), Source)?;
	}

	Ok(())
}

/// The specifier a file at `Depth` directories below the root uses to reach a
/// helper.
pub fn Specifier(Depth:usize, Name:&str) -> String {
	format!("{}{}/{}.js", "../".repeat(Depth), DIRECTORY, Name)
}

/// The module name OXC emits, per helper.
pub fn Emitted(Name:&str) -> String {
	format!("@oxc-project/runtime/helpers/{}", Name)
}

/// The helper sources, in the order of `NAMES`.
const SOURCE:[&str; 4] = [
	// decorate - the classic TypeScript `__decorate`.
	r#"export default function _decorate(decorators, target, key, desc) {
	var c = arguments.length,

		r = c < 3
			? target
			: desc === null
				? (desc = Object.getOwnPropertyDescriptor(target, key))

				: desc,

		d;

	if (typeof Reflect === "object" && typeof Reflect.decorate === "function") {

		r = Reflect.decorate(decorators, target, key, desc);
	} else {

		for (var i = decorators.length - 1; i >= 0; i--) {
			if ((d = decorators[i])) {
				r = (c < 3 ? d(r) : c > 3 ? d(target, key, r) : d(target, key)) || r;
			}
		}
	}

	return c > 3 && r && Object.defineProperty(target, key, r), r;
}

"#,
	// decorateParam - the classic TypeScript `__param`.
	r#"export default function _decorateParam(paramIndex, decorator) {
	return function (target, key) {

		decorator(target, key, paramIndex);
	};
}

"#,
	// decorateMetadata - the classic TypeScript `__metadata`.
	r#"export default function _decorateMetadata(metadataKey, metadataValue) {
	if (typeof Reflect === "object" && typeof Reflect.metadata === "function") {

		return Reflect.metadata(metadataKey, metadataValue);
	}
}

"#,
	// usingCtx - `using` declarations, lowered to explicit disposal.
	r#"export default function _usingCtx() {
	var f = typeof Symbol !== "undefined" ? Symbol.dispose : undefined;

	if (!f) {

		throw new Error("Symbol.dispose is not defined");
	}

	var e = function () {

			this._ = null;
		},

		r = [];

	e.prototype.u = function (value) {

		if (value !== null && value !== undefined) {
			if (typeof value !== "object" && typeof value !== "function") {
				throw new TypeError("Object expected.");
			}

			var dispose;

			if (f) {
				dispose = value[f];
			}

			if (typeof dispose !== "function") {
				throw new TypeError("Object not disposable.");
			}

			r.push([this, value]);
		}
	};

	e.prototype.d = function (error) {

		var entry;

		while ((entry = r.pop())) {
			try {
				entry[1][f]();
			} catch (inner) {
				error = error
					? new Error("An error was thrown while disposing.", {
							cause: inner,
						})

					: inner;
			}
		}

		if (error) {
			throw error;
		}
	};

	return new e();
}

"#,
];
