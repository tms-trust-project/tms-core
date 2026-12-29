use thiserror::Error;

use crate::v2::domain::entities::application_client_secret::{HashedApplicationClientSecretValue, ApplicationClientSecret};

#[async_trait::async_trait]
pub trait ApplicationClientSecretRepository: Send + Sync {
    async fn get_by_hash(&self, hash: HashedApplicationClientSecretValue) -> Result<Option<ApplicationClientSecret>, ApplicationClientSecretRepositoryError>;
}

#[derive(Clone, Debug, Error)]
pub enum ApplicationClientSecretRepositoryError {
    #[error("Internal error")]
    Internal
}