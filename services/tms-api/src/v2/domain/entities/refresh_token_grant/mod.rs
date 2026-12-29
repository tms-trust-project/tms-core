use crate::v2::shared_kernel::timestamp::Timestamp;

pub struct RefreshTokenGrant {
    id: RefreshTokenGrantId,
    refresh_token_id: RefreshTokenId,
    refresh_token_hash: String,
    expiration: Timestamp,
    revoked: bool,
    revoked_at: Option<Timestamp>,
    created_at: Timestamp,
}

pub struct RefreshTokenGrantId(String);

impl RefreshTokenGrantId {
    pub fn into_inner(&self) -> &str {
        &self.0
    }
}

pub struct RefreshTokenId(String);

impl RefreshTokenId {
    pub fn into_inner(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "refresh_token_grant.test.rs"]
mod refresh_token_grant_test;
