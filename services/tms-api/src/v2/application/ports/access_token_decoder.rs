use thiserror::Error;

use crate::v2::domain::entities::access_token::AccessToken;
use crate::v2::domain::entities::{
    access_token_grant::AccessTokenId, application_client::ApplicationClientId,
    external_identity::ExternalIdentityId,
};
use crate::v2::shared_kernel::{identifiers::TmsIdentityId, timestamp::Timestamp};

#[async_trait::async_trait]
pub trait AccessTokenDecoder {
    async fn decode(
        &self,
        access_token: AccessToken,
    ) -> Result<AccessTokenClaims, AccessTokenDecodeError>;
}

#[derive(Clone, Debug)]
pub struct AccessTokenClaims {
    access_token_id: AccessTokenId,
    issuer: String,
    subject: TmsIdentityId,
    external_identity_id: ExternalIdentityId,
    application_client_id: ApplicationClientId,
    expiration: Timestamp,
    issued_at: Timestamp,
    access_token_hash: String,
}

impl AccessTokenClaims {
    pub fn access_token_id(&self) -> &AccessTokenId {
        &self.access_token_id
    }

    pub fn issuer(&self) -> &str {
        &self.issuer
    }

    pub fn subject(&self) -> &TmsIdentityId {
        &self.subject
    }

    pub fn tms_identity_id(&self) -> &TmsIdentityId {
        &self.subject
    }

    pub fn external_identity_id(&self) -> &ExternalIdentityId {
        &self.external_identity_id
    }

    pub fn application_client_id(&self) -> &ApplicationClientId {
        &self.application_client_id
    }

    pub fn expiration(&self) -> &Timestamp {
        &self.expiration
    }

    pub fn issued_at(&self) -> &Timestamp {
        &self.issued_at
    }

    pub fn access_token_hash(&self) -> &str {
        &self.access_token_hash
    }

    pub fn is_expired(&self) -> bool {
        self.expiration().is_before(Timestamp::now())
    }
}

#[derive(Clone, Debug, Error)]
pub enum AccessTokenDecodeError {
    #[error("")]
    Deserilization,

    #[error("")]
    SignatureVerification,
}
