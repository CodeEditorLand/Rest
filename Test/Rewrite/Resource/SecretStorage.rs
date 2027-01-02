//! # Test::Rewrite::Resource::SecretStorage: secret storage

#[path = "SecretStorage/SecretStorageAbsentWhenNoOption.rs"]
pub mod SecretStorageAbsentWhenNoOption;

#[path = "SecretStorage/SecretStorageProviderIsRewritten.rs"]
pub mod SecretStorageProviderIsRewritten;

#[path = "SecretStorage/SecretStorageSecondRunIsAlreadyPresent.rs"]
pub mod SecretStorageSecondRunIsAlreadyPresent;
