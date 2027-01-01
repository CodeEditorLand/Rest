//! # Fact::Upstream::EffectClaims::Classify: classify reflected claims against upstream VS Code facts
//!
//! ## Contract
//!
//! - `Fn(Rows, Protocol, Api, Wires) -> Report`: classifies every reflected
//!   claim row by its authoritative origin: `ProtocolMethod` (matches a
//!   `Store::Upstream::VSCodeProtocolMethod` method), `ApiDeclaration` (matches
//!   a `Store::Upstream::VSCodeAPI` declaration), `LandPolicy` (non-Exact
//!   pattern claims and Exact claims resolved against the channel wire
//!   vocabulary) or `Unknown` (an Exact claim matching no upstream fact and no
//!   wire). Matching normalises case/`.`/`:` and compares the `$`-stripped
//!   method stem; no method or wire name is listed here.
//! - `Summary` counts total/exact rows, `MainThread` rows (rows whose `Domain`
//!   is `MainThread`, i.e. the domain's support arms plus its two live family
//!   methods) and each origin class so callers can pin the 425-row (421 Exact /
//!   46 MainThread) parity without hard-coding counts in this owner.
//! - `Findings(Report)` reports every `Unknown` Exact claim as a typed
//!   `effect-claim-unclassified` gap; a clean report is the parity evidence for
//!   switching reflection from the Mountain AST scanner to upstream facts.
//! - `MUST` stay pure over facts already read from `Store::Upstream` and
//!   `Common::IPC::Channel`; no file I/O and no AST scanning here.
//!
//! ## Limits
//!
//! - Classification is stem-based and conservative: a claim matching both a
//!   protocol method and an API declaration is `ProtocolMethod`; a match never
//!   rewrites the reflected method or changes `Known`.
//! - `Unknown` is a gap signal, not a refusal: reflection still emits the row
//!   (compatibility overlays decide how an old/new version treats it).

/// The authoritative origin class of one reflected claim row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
	ProtocolMethod,

	ApiDeclaration,

	LandPolicy,

	Unknown,
}

impl Origin {
	/// Stable kebab-case origin key.
	pub fn Key(&self) -> &'static str {
		match self {
			Origin::ProtocolMethod => "protocol-method",

			Origin::ApiDeclaration => "api-declaration",

			Origin::LandPolicy => "land-policy",

			Origin::Unknown => "unknown",
		}
	}
}

/// One reflected claim row with its classified origin.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Classified {
	pub Domain: String,

	pub Method: String,

	pub Kind: String,

	pub Known: bool,

	pub Origin: Origin,
}

/// Counts by origin and reflection class.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Summary {
	pub Total: usize,

	pub Exact: usize,

	pub MainThread: usize,

	pub ProtocolMethod: usize,

	pub ApiDeclaration: usize,

	pub LandPolicy: usize,

	pub Unknown: usize,
}

/// One parity/classification finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
	pub Code: &'static str,

	pub Subject: String,

	pub Detail: String,
}

/// The classification report over one reflected claim table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
	pub Rows: Vec<Classified>,

	pub Summary: Summary,
}

fn Stem(Value: &str) -> String {
	let Normalized = super::Contract::Normalise::Fn(Value);

	Normalized
		.rsplit(':')
		.next()
		.unwrap_or(Normalized.as_str())
		.trim_start_matches('$')
		.to_string()
}

fn Matches_Protocol(Claim: &str, Method: &str) -> bool {
	let Claim_Stem = Stem(Claim);

	let Method_Stem = Stem(Method);

	if Claim_Stem.is_empty() || Method_Stem.is_empty() {
		return false;
	}

	Claim_Stem == Method_Stem
		|| super::Contract::Normalise::Fn(Claim)
			.ends_with(&format!(":{Method_Stem}"))
}

fn Matches_API(Claim: &str, Api: &Store::Upstream::VSCodeAPI::Type) -> bool {
	let Claim_Stem = Stem(Claim);

	if Claim_Stem.is_empty() {
		return false;
	}

	for Candidate in [Api.Method.as_str(), Api.Key.as_str(), Api.ID.as_str()] {
		let Candidate_Stem = Stem(Candidate);

		if !Candidate_Stem.is_empty()
			&& (Claim_Stem == Candidate_Stem
				|| Claim_Stem.ends_with(&Candidate_Stem))
		{
			return true;
		}
	}

	false
}

/// Classify every reflected claim row against upstream protocol/API facts and
/// wires.
pub fn Fn(
	Rows: &[Row::Struct],

	Protocol: &[Store::Upstream::VSCodeProtocolMethod::Type],

	Api: &[Store::Upstream::VSCodeAPI::Type],

	Wires: &bbtree::unsync::BBTreeSet<String>,
) -> Report {
	let mut Classified_Rows: Vec<Classified> = Vec::with_capacity(Rows.len());

	let mut Summary = Summary { Total: Rows.len(), ..Summary::default() };

	for Row in Rows {
		let Exact = Row.Kind == "Exact";

		if Exact {
			Summary.Exact += 1;
		}

		if Row.Domain == "MainThread" {
			Summary.MainThread += 1;
		}

		let Origin = if !Exact {
			Origin::LandPolicy
		} else if Protocol
			.iter()
			.any(|Each| Matches_Protocol(&Row.Method, &Each.Method))
		{
			Origin::ProtocolMethod
		} else if Api.iter().any(|Each| Matches_API(&Row.Method, Each)) {
			Origin::ApiDeclaration
		} else if Row.Known
			|| super::Contract::Resolves::Fn(
				Wires,
				&super::Contract::Normalise::Fn(&Row.Method),
			) {
			Origin::LandPolicy
		} else {
			Origin::Unknown
		};

		match Origin {
			Origin::ProtocolMethod => Summary.ProtocolMethod += 1,

			Origin::ApiDeclaration => Summary.ApiDeclaration += 1,

			Origin::LandPolicy => Summary.LandPolicy += 1,

			Origin::Unknown => Summary.Unknown += 1,
		}

		Classified_Rows.push(Classified {
			Domain: Row.Domain.clone(),
			Method: Row.Method.clone(),
			Kind: Row.Kind.clone(),
			Known: Row.Known,
			Origin,
		});
	}

	Report { Rows: Classified_Rows, Summary }
}

/// Report every Unknown Exact claim as a typed gap finding.
pub fn Findings(Report: &Report) -> Vec<Finding> {
	Report
		.Rows
		.iter()
		.filter(|Each| Each.Origin == Origin::Unknown)
		.map(|Each| Finding {
			Code:"effect-claim-unclassified",

			Subject:format!("{}:{}", Each.Domain, Each.Method),

			Detail:format!(
				"exact effect claim `{}` in domain `{}` matches no upstream protocol/API fact and no channel wire",

				Each.Method, Each.Domain
			),
		})
		.collect()
}

/// Expected reflection counts supplied by the caller (for example 425 total,
/// 421 Exact, 46 MainThread) so no count is hard-coded in this owner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Expected {
	pub Total: usize,

	pub Exact: usize,

	pub MainThread: usize,
}

/// Compare a report summary against the caller-supplied expected parity counts.
pub fn Parity(Report: &Report, Expected: &Expected) -> Vec<Finding> {
	let mut Out: Vec<Finding> = Vec::new();

	for (Code, Actual, Wanted) in [
		("effect-claim-parity-total", Report.Summary.Total, Expected.Total),
		("effect-claim-parity-exact", Report.Summary.Exact, Expected.Exact),
		(
			"effect-claim-parity-mainthread",
			Report.Summary.MainThread,
			Expected.MainThread,
		),
	] {
		if Actual != Wanted {
			Out.push(Finding {
				Code,

				Subject: String::from("Summary"),

				Detail: format!("{Code}: actual={Actual} expected={Wanted}"),
			});
		}
	}

	Out
}

#[cfg(test)]
mod Test {
	use super::{Findings, Fn, Origin};
	use crate::Fact::Upstream::EffectClaims::Contract::Row;

	fn Claim(
		Domain: &str,

		Method: &str,

		Kind: &str,

		Known: bool,
	) -> Row::Struct {
		Row::Struct {
			Domain: Domain.to_string(),

			Method: Method.to_string(),

			Kind: Kind.to_string(),

			Known,
		}
	}

	#[test]
	fn classifies_protocol_api_land_policy_and_unknown() {
		let Rows = vec![
			Claim("Terminal", "$acceptTerminalProcessData", "Exact", false),
			Claim("Window", "showMessage", "Exact", false),
			Claim("Webview", "webview.customEditor.create", "Exact", true),
			Claim("Webview", "webview.", "Prefix", false),
			Claim("Probe", "probe.missing", "Exact", false),
			Claim("MainThread", "prepareCallHierarchy", "Exact", true),
			Claim(
				"Diagnostics",
				"MainThreadDiagnosticsShape.clear",
				"Exact",
				true,
			),
		];

		let Protocol = vec![Store::Upstream::VSCodeProtocolMethod::Type {
			Owner: "MainThreadTerminalService".to_string(),

			OwnerKind: "MainThread".to_string(),

			Method: "$acceptTerminalProcessData".to_string(),

			Channel: "terminal".to_string(),

			Params: Vec::new(),

			ParamTypes: Vec::new(),

			Return: "void".to_string(),

			ReturnNames: Vec::new(),

			ReturnOptionalThenable: false,

			ReturnVoid: true,

			TypeParams: Vec::new(),

			Event: false,

			Register: false,
		}];

		let Api = vec![Store::Upstream::VSCodeAPI::Type {
			ID: "window.showMessage".to_string(),

			Plane: "vscode.d.ts".to_string(),

			Mechanism: "method".to_string(),

			Key: "showMessage".to_string(),

			Method: "showMessage".to_string(),

			Signature:
				"showMessage(severity, message): Thenable<string|undefined>"
					.to_string(),

			Owner: "Window".to_string(),

			Provider: "ExtHostWindow".to_string(),

			Source: "vscode.d.ts".to_string(),

			Status: "Declared".to_string(),

			Derivation: "Schema".to_string(),
		}];

		let Wires: bbtree::unsync::BBTreeSet<String> =
			bbtree::unsync::BBTreeSet::new();

		let Report = Fn(&Rows, &Protocol, &Api, &Wires);

		assert_eq!(Report.Summary.Total, 7);

		assert_eq!(Report.Summary.Exact, 6);

		assert_eq!(Report.Summary.MainThread, 1);

		assert_eq!(Report.Rows[0].Origin, Origin::ProtocolMethod);

		assert_eq!(Report.Rows[1].Origin, Origin::ApiDeclaration);

		assert_eq!(Report.Rows[2].Origin, Origin::LandPolicy);

		assert_eq!(Report.Rows[3].Origin, Origin::LandPolicy);

		assert_eq!(Report.Rows[4].Origin, Origin::Unknown);

		assert_eq!(Report.Rows[5].Origin, Origin::LandPolicy);

		assert_eq!(Report.Rows[6].Origin, Origin::LandPolicy);

		assert_eq!(Findings(&Report).len(), 1);
	}
}

use super::Contract::Row;
