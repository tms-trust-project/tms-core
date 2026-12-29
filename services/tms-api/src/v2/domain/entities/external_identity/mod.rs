use uuid::Uuid;

use crate::v2::domain::entities::authorization_server::AuthorizationServerId;
use crate::v2::shared_kernel::identifiers::TmsIdentityId;

#[derive(Clone, Debug)]
pub struct ExternalIdentity {
    id: ExternalIdentityId,
    tms_identity_id: TmsIdentityId,
    authorization_server_id: AuthorizationServerId,
    subject: String,
    enabled: bool,
}

impl ExternalIdentity {
    pub fn id(&self) -> &ExternalIdentityId {
        &self.id
    }

    pub fn tms_identity_id(&self) -> &TmsIdentityId {
        &self.tms_identity_id
    }

    pub fn authorization_server_id(&self) -> &AuthorizationServerId {
        &self.authorization_server_id
    }

    pub fn subject(&self) -> &str {
        &self.subject
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn disabled(&self) -> bool {
        !self.enabled
    }
}

#[derive(Clone, Debug)]
pub struct ExternalIdentityId(Uuid);

impl ExternalIdentityId {
    pub fn into_inner(&self) -> Uuid {
        self.0
    }
}

#[cfg(test)]
#[path = "external_identity.test.rs"]
mod external_identity_test;
