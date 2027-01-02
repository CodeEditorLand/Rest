//! # Test::Configure::EditContext: edit-context configuration tests: default flipping, refusals and idempotence

#[path = "EditContext/AlreadyFalseIsUnchanged.rs"]
pub mod AlreadyFalseIsUnchanged;

#[path = "EditContext/DefaultIsFlipped.rs"]
pub mod DefaultIsFlipped;

#[path = "EditContext/NonBooleanDefaultIsRefused.rs"]
pub mod NonBooleanDefaultIsRefused;

#[path = "EditContext/OtherOptionIsNotFlipped.rs"]
pub mod OtherOptionIsNotFlipped;

#[path = "EditContext/ParseErrorIsRefused.rs"]
pub mod ParseErrorIsRefused;

#[path = "EditContext/SecondRunIsUnchanged.rs"]
pub mod SecondRunIsUnchanged;
