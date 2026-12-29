use uuid::Uuid;

use crate::v2::shared_kernel::identifiers::TmsIdentityId;
use crate::v2::domain::entities::application_client::ApplicationClientId;
use crate::v2::domain::entities::external_identity::ExternalIdentityId;
use crate::v2::domain::entities::resource_provider::{ResourceServerId, ResourceId};
use crate::v2::shared_kernel::timestamp::Timestamp;


pub struct Delegation {
    id: DelegationId,
    granted_by: TmsIdentityId,
    application_client_id: ApplicationClientId,
    external_identity_id: ExternalIdentityId,
    resource_server_id: ResourceServerId,
    resource_ids: Vec<ResourceId>,
    granted_at: Timestamp,
    expires_at: Option<Timestamp>,
    revoked_at: Option<Timestamp>,
}

pub struct DelegationId(Uuid);

impl DelegationId {
    pub fn into_inner(&self) -> Uuid {
        self.0
    }
}

#[cfg(test)]
#[path = "delegation.test.rs"]
mod delegation_test;
