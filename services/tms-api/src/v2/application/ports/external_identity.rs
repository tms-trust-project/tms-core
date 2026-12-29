use thiserror::Error;

use crate::v2::domain::entities::external_identity::{ExternalIdentity, ExternalIdentityId};

#[async_trait::async_trait]
pub trait ExternalIdentityRepository: Send + Sync {
    async fn get_by_id(
        &self,
        id: &ExternalIdentityId,
    ) -> Result<Option<ExternalIdentity>, ExternalIdentityRepositoryError>;
}

#[derive(Clone, Debug, Error)]
pub enum ExternalIdentityRepositoryError {
    #[error("Internal error")]
    Internal,
}
