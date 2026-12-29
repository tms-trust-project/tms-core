use thiserror::Error;

use crate::v2::shared_kernel::timestamp::Timestamp;
use crate::v2::application::ports::access_token_decoder::AccessTokenClaims;

#[derive(Clone, Debug)]
pub struct AccessTokenGrant {
    id: AccessTokenId,
    access_token_hash: String,
    expiration: Timestamp,
    revoked_at: Option<Timestamp>,
    created_at: Timestamp,
}

impl AccessTokenGrant {
    pub fn id(&self) -> &AccessTokenId {
        &self.id
    }

    pub fn access_token_hash(&self) -> &str {
        &self.access_token_hash
    }

    pub fn expiration(&self) -> &Timestamp {
        &self.expiration
    }

    pub fn expired(&self) -> bool {
        self.expiration.is_before(Timestamp::now())
    }

    pub fn revoked_at(&self) -> Option<&Timestamp> {
        self.revoked_at.as_ref()
    }

    pub fn revoked(&self) -> bool {
        self.revoked_at.is_some()
    }

    pub fn created_at(&self) -> &Timestamp {
        &self.created_at
    }

    pub fn validate(&self, claims: &AccessTokenClaims) -> Result<(), AccessTokenValidationError> {
        if self.expired() {
            return Err(AccessTokenValidationError::Expired)
        };

        if self.revoked() {
            return Err(AccessTokenValidationError::Expired)
        };

        if claims.access_token_hash() != self.access_token_hash() {
            return Err(AccessTokenValidationError::TokenHashMismatch)
        }

        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct AccessTokenId(String);

impl AccessTokenId {
    pub fn into_inner(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Error)]
pub enum AccessTokenValidationError {
    #[error("Access token revoked")]
    Revoked,

    #[error("Access token expired")]
    Expired,

    #[error("Access token hash does not match the hash of the access token grant")]
    TokenHashMismatch,
}

#[cfg(test)]
#[path = "access_token_grant.test.rs"]
mod access_token_grant_test;
