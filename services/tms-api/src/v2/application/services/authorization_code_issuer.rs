use thiserror::Error;

use std::sync::Arc;

use crate::v2::application::ports::authorization_code::AuthorizationCodeGeneratorError;
use crate::v2::application::ports::authorization_code_grant::SaveAuthorizationCodeGrantError;
use crate::v2::application::ports::{
    authorization_code_grant::AuthorizationCodeGrantRepository,
    application_client::{ApplicationClientRepository, ApplicationClientRepositoryError},
    application_client_secret_repository::ApplicationClientSecretRepository,
    sercret_hasher::{SecretHasher, SecretHasherError},
    application_client_secret_repository::ApplicationClientSecretRepositoryError,
    authorization_code::AuthorizationCodeGenerator,
};
use crate::v2::domain::entities::application_client::ApplicationClientId;
use crate::v2::domain::entities::application_client_secret::{ApplicationClientSecretValue, HashedApplicationClientSecretValue};
use crate::v2::domain::entities::authorization_code_grant::AuthorizationCodeGrant;
use crate::v2::domain::entities::authorization_code::{AuthorizationCodeValue, HashedAuthorizationCodeValue};
use crate::v2::shared_kernel::timestamp::TimestampError;

pub struct AuthorizationCodeIssuer {
    authorization_code_grant_repo: Arc<dyn AuthorizationCodeGrantRepository>,
    authorization_code_generator: Arc<dyn AuthorizationCodeGenerator>,
    application_client_repo: Arc<dyn ApplicationClientRepository>,
    application_client_secret_repo: Arc<dyn ApplicationClientSecretRepository>,
    secret_hasher: Arc<dyn SecretHasher>,
}

impl AuthorizationCodeIssuer {
    const AUTHORIZATION_CODE_PREFIX: &'static str = "tms_ac_";
    const DEFAULT_AUTH_CODE_EXPIRATION_MINUTES: u32 = 10;

    pub async fn issue_authorization_code(
        &self,
        client_id: ApplicationClientId,
        client_secret: ApplicationClientSecretValue,
    ) -> Result<AuthorizationCodeValue, AuthorizationCodeIssuerError> {
        let maybe_client = self.application_client_repo.get_by_id(client_id.clone())
            .await
            .map_err(AuthorizationCodeIssuerError::from)?;

        let client = match maybe_client {
            Some(c) => c,
            None => return Err(AuthorizationCodeIssuerError::MissingApplicationClient(client_id.into_inner().to_string()))
        };

        if client.disabled() {
            return Err(AuthorizationCodeIssuerError::ApplicationClientDisabled(client.id().into_inner().to_string()))
        }

        let hashed_secret = HashedApplicationClientSecretValue::try_from_value(
            &client_secret,
            self.secret_hasher.as_ref()
        )
            .await
            .map_err(AuthorizationCodeIssuerError::SecretHasher)?;

        if let None = self.application_client_secret_repo.get_by_hash(hashed_secret).await? {
            return Err(AuthorizationCodeIssuerError::InvalidApplicationClientSecret)
        }

        let authorization_code = self.authorization_code_generator
            .generate(Self::AUTHORIZATION_CODE_PREFIX)
            .await?;

        let hashed_authorization_code = HashedAuthorizationCodeValue::try_from_value(
            &authorization_code,
            self.secret_hasher.as_ref()
        )
            .await
            .map_err(AuthorizationCodeIssuerError::SecretHasher)?;

        let grant = AuthorizationCodeGrant::new(
            hashed_authorization_code,
            client.id().clone(),
            Self::DEFAULT_AUTH_CODE_EXPIRATION_MINUTES,
        )?;

        let _ = match self.authorization_code_grant_repo.save(&grant).await {
            Ok(g) => g,
            Err(SaveAuthorizationCodeGrantError::Duplicate) => return Err(AuthorizationCodeIssuerError::AuthorizationCodeAlreadyIssued),
            Err(SaveAuthorizationCodeGrantError::Internal) => return Err(AuthorizationCodeIssuerError::FailedToSaveAuthorizationCode),
        };
        
        Ok(authorization_code)
    }
}

#[derive(Clone, Debug, Error)]
pub enum AuthorizationCodeIssuerError {
    #[error(transparent)]
    ApplicationClientRepo(#[from] ApplicationClientRepositoryError),

    #[error("Authorization code previously issued")]
    AuthorizationCodeAlreadyIssued,

    #[error("Failed to save authorization code")]
    FailedToSaveAuthorizationCode,

    #[error(transparent)]
    ApplicationClientSecretRepo(#[from] ApplicationClientSecretRepositoryError),

    #[error(transparent)]
    AuthorizationCodeGenerator(#[from] AuthorizationCodeGeneratorError),

    #[error("Invalid expiration: Overflow")]
    InvalidExpiration(#[from] TimestampError),

    #[error("Invalid application client secret")]
    InvalidApplicationClientSecret,

    #[error(transparent)]
    SecretHasher(#[from] SecretHasherError),

    #[error("Application client not found with id '{0}'")]
    MissingApplicationClient(String),

    #[error("Application client '{0}' disabled")]
    ApplicationClientDisabled(String),
}