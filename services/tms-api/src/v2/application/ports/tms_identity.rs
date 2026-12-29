use thiserror::Error;

use crate::v2::domain::entities::tms_identity::TmsIdentity;
use crate::v2::shared_kernel::identifiers::TmsIdentityId;

#[async_trait::async_trait]
pub trait TmsIdentityRepository: Send + Sync {
    async fn get_by_id(&self, id: &TmsIdentityId) -> Result<Option<TmsIdentity>, TmsIdentityRepositoryError>;
}

#[derive(Clone, Debug, Error)]
pub enum TmsIdentityRepositoryError {
    #[error("")]
    Internal
}