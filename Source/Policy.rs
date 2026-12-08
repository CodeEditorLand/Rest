//! # Policy: the operations that are not ordinary compatibility passes
//!
//! ## What this is
//!
//! The names of the operations that weaken a trust boundary - webview sandbox,
//! content security policy, origin checks, internal service exposure - and a
//! decision that refuses them unless a caller states that it is applying a
//! security policy on purpose.
//!
//! ## Why it exists
//!
//! These arrived as ordinary transforms in a compatibility pipeline, so a
//! migration that ported everything uniformly would have carried a security
//! downgrade forward as if it were a bug fix. The refusal is the point: an
//! operation on this list cannot be selected by accident, and the caller has to
//! name the policy it is applying.
//!
//! ## What it refuses
//!
//! - A sensitive operation without an explicit policy: `Refuse`.
//! - A silent classification: the list is data, and every entry is a name the
//!   caller can match against.
//!
//! Implementation detail: this is a guard, not a qualification. Allowing a
//! sensitive operation says the caller asked for it; it says nothing about
//! whether the resulting boundary is safe.

/// What a caller may do with one operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
	/// The operation is an ordinary mutation.
	Allow,

	/// The operation changes a trust boundary; it needs an explicit policy.
	Refuse,
}

/// The operations that weaken a trust boundary.
pub fn Sensitive() -> Vec<&'static str> {
	vec![
		"StripWebviewIframeSandbox",
		"PatchWebviewIframeServiceWorker",
		"RewriteWebviewShellCSP",
		"InjectWebviewBlobURLRewrite",
		"ExposeWorkbenchAccessor",
	]
}

/// Decide whether an operation may be selected without an explicit policy.
pub fn Review(Operation:&str) -> Decision {
	match Sensitive().contains(&Operation) {
		true => Decision::Refuse,

		false => Decision::Allow,
	}
}

/// Whether a caller supplied the policy a sensitive operation requires.
pub fn Permit(Operation:&str, Policy:Option<&str>) -> Decision {
	match Review(Operation) {
		Decision::Allow => Decision::Allow,

		Decision::Refuse => {
			match Policy {
				Some(Each) => {
					match Each.trim().is_empty() {
						true => Decision::Refuse,

						false => Decision::Allow,
					}
				},

				None => Decision::Refuse,
			}
		},
	}
}
