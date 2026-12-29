use thiserror::Error;

use crate::v2::domain::entities::authorization_code_grant::AuthorizationCodeGrant;

#[async_trait::async_trait]
pub trait AuthorizationCodeGrantRepository: Send + Sync {
    async fn save(&self, grant: &AuthorizationCodeGrant) -> Result<(), SaveAuthorizationCodeGrantError>;
    async fn get_by_auth_code_hash(&self, hash: &str) -> Result<Option<AuthorizationCodeGrant>, AuthorizationCodeGrantRepositoryError>;
}

#[derive(Clone, Debug, Error)]
pub enum SaveAuthorizationCodeGrantError {
    #[error("Duplicate authorization code")]
    Duplicate,

    #[error("Internal error")]
    Internal,
}

#[derive(Clone, Debug, Error)]
pub enum AuthorizationCodeGrantRepositoryError {
    #[error("Internal error")]
    Internal
}