//! # Test::Rewrite::Resource::SecretStorage: secret-storage rewrite tests: absent option, provider rewrite and second runs

#[path = "SecretStorage/SecretStorageAbsentWhenNoOption.rs"]
pub mod SecretStorageAbsentWhenNoOption;

#[path = "SecretStorage/SecretStorageProviderIsRewritten.rs"]
pub mod SecretStorageProviderIsRewritten;

#[path = "SecretStorage/SecretStorageSecondRunIsAlreadyPresent.rs"]
pub mod SecretStorageSecondRunIsAlreadyPresent;
