use uuid::Uuid;
use thiserror::Error;

use crate::v2::shared_kernel::timestamp::{Timestamp, TimestampError};
use crate::v2::domain::entities::application_client::ApplicationClientId;
use crate::v2::domain::entities::authorization_code::HashedAuthorizationCodeValue;

#[derive(Clone, Debug)]
pub struct AuthorizationCodeGrant {
    id: AuthorizationCodeGrantId,
    authorization_code_hash: HashedAuthorizationCodeValue,
    application_client_id: ApplicationClientId,
    expiration: Timestamp,
    revoked_at: Option<Timestamp>,
    created_at: Timestamp,
    consumed_at: Option<Timestamp>,
}

impl AuthorizationCodeGrant {
    pub fn id(&self) -> &AuthorizationCodeGrantId {
        &self.id
    }

    pub fn authorization_code_hash(&self) -> &HashedAuthorizationCodeValue {
        &self.authorization_code_hash
    }

    pub fn application_client_id(&self) -> &ApplicationClientId {
        &self.application_client_id
    }

    pub fn expiration(&self) -> &Timestamp {
        &self.expiration
    }

    pub fn expired(&self) -> bool {
        self.expiration.is_before(Timestamp::now())
    }

    pub fn revoked(&self) -> bool {
        self.revoked_at.is_some()
    }

    pub fn revoked_at(&self) -> Option<&Timestamp> {
        self.revoked_at.as_ref()
    }

    pub fn created_at(&self) -> &Timestamp {
        &self.created_at
    }

    pub fn consumed_at(&self) -> Option<&Timestamp> {
        self.consumed_at.as_ref()
    }

    pub fn consumed(&self) -> bool {
        self.consumed_at.is_some()
    }

    pub fn consume(&mut self) -> Result<(), ConsumeAuthorizationCodeError> {
        if self.consumed() {
            return Err(ConsumeAuthorizationCodeError::AlreadyConsumed)
        }

        if self.revoked() {
            return Err(ConsumeAuthorizationCodeError::Revoked)
        }

        if self.expired() {
            return Err(ConsumeAuthorizationCodeError::Expired)
        }

        self.consumed_at = Some(Timestamp::now());

        Ok(())
    }

    pub fn new(
        authorization_code_hash: HashedAuthorizationCodeValue,
        application_client_id: ApplicationClientId,
        expires_after_minutes: u32,
    ) -> Result<Self, TimestampError> {
        let created_at = Timestamp::now();
        let expiration = Timestamp::new_from_offset_minutes(&created_at, expires_after_minutes)?;
        
        Ok(Self {
            id: AuthorizationCodeGrantId::new(),
            authorization_code_hash,
            application_client_id,
            expiration,
            revoked_at: None,
            consumed_at: None,
            created_at,
        })
    }
}

#[derive(Clone, Debug, Error)]
pub enum ConsumeAuthorizationCodeError {
    #[error("Revoked authorization code cannot be consumed")]
    Revoked,

    #[error("Authorization code already consumed")]
    AlreadyConsumed,

    #[error("Authorization code has expired")]
    Expired,
}

#[derive(Clone, Debug)]
pub struct AuthorizationCodeGrantId(Uuid);

impl AuthorizationCodeGrantId {
    pub fn new() -> Self {
        Self(Uuid::now_v7())
    }

    pub fn into_inner(&self) -> &Uuid {
        &self.0
    }
}

#[cfg(test)]
#[path = "authorization_code_grant.test.rs"]
mod authorization_code_grant_test;
