use uuid::Uuid;

use crate::v2::application::ports::sercret_hasher::{SecretHasher, SecretHasherError};
use crate::v2::domain::entities::application_client::ApplicationClientId;

#[derive(Clone, Debug)]
pub struct ApplicationClientSecret {
    id: ApplicationClientSecretId,
    application_client_id: ApplicationClientId,
    secret_hash: String,
    description: String,
}

impl ApplicationClientSecret {
    pub fn id(&self) -> &ApplicationClientSecretId {
        &self.id
    }

    pub fn application_client_id(&self) -> &ApplicationClientId {
        &self.application_client_id
    }

    pub fn secret_hash(&self) -> &str {
        &self.secret_hash
    }

    pub fn description(&self) -> &str {
        &self.description
    }
}

#[derive(Clone, Debug)]
pub struct ApplicationClientSecretId(Uuid);

impl ApplicationClientSecretId {
    pub fn into_inner(&self) -> Uuid {
        self.0
    }
}

pub struct ApplicationClientSecretValue(String);

impl ApplicationClientSecretValue {
    pub fn into_inner(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for ApplicationClientSecretValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ApplicationClientSecretValue([REDACTED])")
    }
}

#[derive(Clone, Eq, PartialEq)]
pub struct HashedApplicationClientSecretValue([u8; 32]);

impl HashedApplicationClientSecretValue {
    pub async fn try_from_value(
        secret: &ApplicationClientSecretValue,
        hasher: &dyn SecretHasher,
    ) -> Result<Self, SecretHasherError> {
        Ok(Self(hasher.hash(secret.into_inner()).await?))
    }
}

#[cfg(test)]
#[path = "application_client_secret.test.rs"]
mod application_client_secret_test;
