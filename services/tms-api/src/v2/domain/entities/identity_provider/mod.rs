use std::collections::HashSet;

use crate::v2::domain::entities::authorization_server::AuthorizationServerId;

#[derive(Clone, Debug)]
pub struct IdentityProvider {
    id: IdentityProviderId,
    description: String,
    authorization_server_ids: HashSet<AuthorizationServerId>,
}

#[derive(Clone, Debug)]
pub struct IdentityProviderId(String);

impl IdentityProviderId {
    pub fn into_inner(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
#[path = "identity_provider.test.rs"]
mod identity_provider_test;
