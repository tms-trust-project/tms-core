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

impl RefreshTokenGrant {
    pub fn id(&self) -> &RefreshTokenGrantId {
        &self.id
    }

    pub fn refresh_token_id(&self) -> &RefreshTokenId {
        &self.refresh_token_id
    }

    pub fn refresh_token_hash(&self) -> &str {
        &self.refresh_token_hash
    }

    pub fn expiration(&self) -> &Timestamp {
        &self.expiration
    }

    pub fn revoked(&self) -> bool {
        self.revoked
    }

    pub fn revoked_at(&self) -> Option<&Timestamp> {
        self.revoked_at.as_ref()
    }

    pub fn created_at(&self) -> &Timestamp {
        &self.created_at
    }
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
