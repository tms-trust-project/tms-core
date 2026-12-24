use uuid::Uuid;

use crate::v2::domain::entities::authorization_server::AuthorizationServerId;
use crate::v2::shared_kernel::identifiers::TmsIdentityId;

pub struct ExternalIdentity {
    id: ExternalIdentityId,
    tms_identity_id: TmsIdentityId,
    authorization_server_id: AuthorizationServerId,
    subject: String,
    enabled: bool,
}

pub struct ExternalIdentityId(Uuid);

impl ExternalIdentityId {
    pub fn into_inner(&self) -> Uuid {
        self.0
    }
}