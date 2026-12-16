//! # Policy: authority for the operations that weaken a trust boundary
//!
//! ## What this is
//!
//! A closed list of the operations Rest realises, the smaller list of those
//! that change a trust boundary, and the **grant** a caller must present for
//! one of them. `Review` classifies an operation; `Permit` decides whether a
//! set of grants authorises it.
//!
//! ## Why it exists
//!
//! These arrived as ordinary transforms in a compatibility pipeline, so a
//! migration that ported everything uniformly would have carried a security
//! downgrade forward as if it were a bug fix. The previous shape refused a
//! sensitive name unless the caller passed *any* non-empty string, which is a
//! guard in shape only: a typo, a path, or an unrelated policy name all passed.
//!
//! A grant names the operation, the target and the scope, so authority is
//! something a record says rather than something a string fails to contradict.
//!
//! ## What it refuses
//!
//! - A sensitive operation without a grant that matches it: `Refuse`.
//! - An operation Rest does not classify: `Unknown`, which `Permit` treats as
//!   `Refuse`. An absent classification is not permission.
//! - A grant with an empty target or scope: it authorises nothing.
//!
//! Implementation detail: this is a guard, not a qualification. A matching
//! grant says the caller asked for the operation; it says nothing about whether
//! the resulting boundary is safe.

/// What a caller may do with one operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
	/// The operation is an ordinary mutation.
	Allow,

	/// The operation changes a trust boundary; it needs a matching grant.
	Refuse,

	/// Rest does not classify this operation at all.
	Unknown,
}

/// One statement of authority: this operation, on this target, in this scope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grant {
	/// The operation the grant is for.
	pub Operation:&'static str,

	/// What it may be applied to.
	pub Target:&'static str,

	/// The boundary or product scope it was granted in.
	pub Scope:&'static str,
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

/// The operations Rest realises that are not security interventions.
pub fn Ordinary() -> Vec<&'static str> {
	vec![
		"Artifact",
		"Configure",
		"Disable",
		"Hoist",
		"Inject",
		"Patch",
		"Replace",
		"Rewrite",
		"Sequential",
		"StaticBlock",
		"Strip",
		"Substitute",
	]
}

/// Classify one operation.
pub fn Review(Operation:&str) -> Decision {
	match Sensitive().contains(&Operation) {
		true => Decision::Refuse,

		false => {
			match Ordinary().contains(&Operation) {
				true => Decision::Allow,

				false => Decision::Unknown,
			}
		},
	}
}

/// Whether the grants authorise one operation.
pub fn Permit(Operation:&str, Grants:&[Grant]) -> Decision {
	match Review(Operation) {
		Decision::Allow => Decision::Allow,

		Decision::Refuse => {
			let Authorised = Grants.iter().any(|Each| {
				Each.Operation == Operation
					&& !Each.Target.trim().is_empty()
					&& !Each.Scope.trim().is_empty()
			});

			match Authorised {
				true => Decision::Allow,

				false => Decision::Refuse,
			}
		},

		// An unclassified operation never acquires authority by being unknown.
		Decision::Unknown => Decision::Refuse,
	}
}
