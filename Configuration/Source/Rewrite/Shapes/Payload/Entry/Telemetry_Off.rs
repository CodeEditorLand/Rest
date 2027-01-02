//! # Rewrite::Shapes::Payload::Entry::Telemetry_Off: the `TelemetryConsentOff` payload entry

pub(crate) const Const: &str = Payload!("TelemetryConsentOff");

use std::{
	borrow::Cow,
	path::{Path, PathBuf},
};

use crate::Rewrite::Shapes::{
	Payload::Macro::Payload,
	Program::Contract::Effect::ContractEffectEnum as Effect,
};
