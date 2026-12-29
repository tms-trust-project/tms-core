use thiserror::Error;

use crate::v2::domain::entities::external_identity::{ExternalIdentity, ExternalIdentityId};
use crate::v2::shared_kernel::identifiers::TmsIdentityId;

#[async_trait::async_trait]
pub trait ExternalIdentityRepository: Send + Sync {
    async fn get_by_id(
        &self,
        id: &ExternalIdentityId,
    ) -> Result<Option<ExternalIdentity>, ExternalIdentityRepositoryError>;

    async fn fetch_all_for_tms_identity_id(
        &self,
        tms_identity_id: &TmsIdentityId,
    ) -> Result<Vec<ExternalIdentity>, ExternalIdentityRepositoryError>;
}

#[derive(Clone, Debug, Error)]
pub enum ExternalIdentityRepositoryError {
    #[error("Internal error")]
    Internal,
}
