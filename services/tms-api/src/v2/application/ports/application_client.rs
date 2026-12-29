use thiserror::Error;

use crate::v2::domain::entities::application_client::{ApplicationClient, ApplicationClientId};

#[async_trait::async_trait]
pub trait ApplicationClientRepository: Send + Sync {
    async fn get_by_id(&self, id: ApplicationClientId) -> Result<Option<ApplicationClient>, ApplicationClientRepositoryError>;
}

#[derive(Clone, Debug, Error)]
pub enum ApplicationClientRepositoryError {
    #[error("Internal error")]
    Internal
}