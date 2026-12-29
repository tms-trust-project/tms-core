use thiserror::Error;

use crate::v2::domain::entities::access_token_grant::{AccessTokenGrant, AccessTokenId};

#[async_trait::async_trait]
pub trait AccessTokenGrantRepository: Send + Sync {
    async fn get_by_access_token_id(&self, id: AccessTokenId) -> Result<Option<AccessTokenGrant>, AccessTokenGrantRepositoryError>;
}

#[derive(Clone, Debug, Error)]
pub enum AccessTokenGrantRepositoryError {
    #[error("Internal error")]
    Internal
}