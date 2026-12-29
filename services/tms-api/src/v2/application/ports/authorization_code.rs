use thiserror::Error;

use crate::v2::domain::entities::authorization_code::AuthorizationCodeValue;

#[async_trait::async_trait]
pub trait AuthorizationCodeGenerator: Send + Sync {
    async fn generate(&self, prefix: &str) -> Result<AuthorizationCodeValue, AuthorizationCodeGeneratorError>;
}

#[derive(Clone, Debug, Error)]
pub enum AuthorizationCodeGeneratorError {
    #[error("Internal error")]
    Internal
}