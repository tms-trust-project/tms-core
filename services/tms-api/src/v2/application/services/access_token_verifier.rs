use std::sync::Arc;

use thiserror::Error;

use crate::v2::domain::entities::access_token::AccessToken;
use crate::v2::application::ports::access_token_decoder::AccessTokenDecoder;
use crate::v2::application::ports::access_token_grant::{AccessTokenGrantRepository, AccessTokenGrantRepositoryError};
use crate::v2::application::ports::external_identity::ExternalIdentityRepository;
use crate::v2::application::ports::tms_identity::TmsIdentityRepository;
use crate::v2::domain::entities::access_token_grant::AccessTokenValidationError;
use crate::v2::shared_kernel::authorization::SecurityContext;

pub struct AccessTokenVerifier {
    access_token_decoder: Arc<dyn AccessTokenDecoder>,
    tms_identity_repo: Arc<dyn TmsIdentityRepository>,
    access_token_grant_repo: Arc<dyn AccessTokenGrantRepository>,
    external_identity_repo: Arc<dyn ExternalIdentityRepository>,
}

impl AccessTokenVerifier {
    pub async fn verify(&self, access_token: AccessToken) -> Result<SecurityContext, AccessTokenVerificationError> {
        let claims = self.access_token_decoder.decode(access_token)
            .await
            .map_err(|e| AccessTokenVerificationError::Decode(e.to_string()))?;
        
        if claims.is_expired() {
            return Err(AccessTokenVerificationError::Expired)
        }

        let maybe_grant = self.access_token_grant_repo
            .get_by_access_token_id(claims.access_token_id().clone())
            .await
            .map_err(AccessTokenVerificationError::from)?;
        
        let grant = match maybe_grant {
            Some(g) => g,
            _ => return Err(AccessTokenVerificationError::Revoked),
        };

        match grant.validate(&claims) {
            Ok(_) => Ok(()),
            Err(AccessTokenValidationError::Expired) => Err(AccessTokenVerificationError::Expired),
            Err(AccessTokenValidationError::Revoked) => Err(AccessTokenVerificationError::Revoked),
            Err(AccessTokenValidationError::TokenHashMismatch) => {
                // Differing hashes signals a potential serious leak of the signing keys
                // TODO Revoke token
                // TODO It would be a good idea to automatically rotate the signing
                // keys and revoke all tokens issued with them
                Err(AccessTokenVerificationError::Revoked)
            },
        }?;

        let maybe_tms_identity = self.tms_identity_repo
            .get_by_id(claims.tms_identity_id())
            .await
            .map_err(|e| AccessTokenVerificationError::Internal(e.to_string()))?;

        let tms_identity = match maybe_tms_identity {
            Some(ident) => ident,
            None => return Err(AccessTokenVerificationError::TmsIdentityNotFound(claims.tms_identity_id().into_inner().to_string()))
        };

        if tms_identity.disabled() {
            return Err(AccessTokenVerificationError::TmsIdentityDisabled)
        }

        let maybe_external_identity = self.external_identity_repo
            .get_by_id(claims.external_identity_id())
            .await
            .map_err(|e| AccessTokenVerificationError::Internal(e.to_string()))?;

        let external_identity = match maybe_external_identity {
            Some(ext_ident) => ext_ident,
            None => return Err(AccessTokenVerificationError::ExternalIdentityNotFound(claims.tms_identity_id().into_inner().to_string()))
        };

        if external_identity.disabled() {
            return Err(AccessTokenVerificationError::ExternalIdentityDisabled)
        }

        let maybe_linked_external_identities = self.external_identity_repo
            .fetch_all_for_tms_identity_id(&tms_identity.id())
            .await;

        let linked_external_identities = match maybe_linked_external_identities {
            Ok(l) => Ok(l),
            Err(_) => Err(AccessTokenVerificationError::FetchLinkeedExternalIdentities),
        }?;

        Ok(SecurityContext::new(
            claims.access_token_id().clone(),
            tms_identity.clone(),
            external_identity.clone(),
            linked_external_identities.clone(),
            claims.application_client_id().clone(),
        ))
    }
}

#[derive(Clone, Debug, Error)]
pub enum AccessTokenVerificationError {
    #[error("Error decoding access token: {0}")]
    Decode(String),

    #[error("Could not find TMS identity: {0}")]
    TmsIdentityNotFound(String),

    #[error("TMS identity disabled")]
    TmsIdentityDisabled,

    #[error("Could not find external identity: {0}")]
    ExternalIdentityNotFound(String),

    #[error("External identity disabled")]
    ExternalIdentityDisabled,

    #[error("Failed to fetch linked external identities")]
    FetchLinkeedExternalIdentities,

    #[error("Access token has been revoked")]
    Revoked,

    #[error("Expired access token")]
    Expired,

    #[error("Internal error: {0}")]
    Internal(String),
}

impl From<AccessTokenGrantRepositoryError> for AccessTokenVerificationError {
    fn from(value: AccessTokenGrantRepositoryError) -> Self {
        use crate::v2::application::ports::access_token_grant::AccessTokenGrantRepositoryError::*;
        match value {
            Internal => AccessTokenVerificationError::Internal("".into())
        }
    }
}