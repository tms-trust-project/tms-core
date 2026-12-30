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

impl Delegation {
    pub fn id(&self) -> &DelegationId {
        &self.id
    }

    pub fn granted_by(&self) -> &TmsIdentityId {
        &self.granted_by
    }

    pub fn application_client_id(&self) -> &ApplicationClientId {
        &self.application_client_id
    }

    pub fn external_identity_id(&self) -> &ExternalIdentityId {
        &self.external_identity_id
    }

    pub fn resource_server_id(&self) -> &ResourceServerId {
        &self.resource_server_id
    }

    pub fn resource_ids(&self) -> &[ResourceId] {
        &self.resource_ids
    }

    pub fn granted_at(&self) -> &Timestamp {
        &self.granted_at
    }

    pub fn expires_at(&self) -> Option<&Timestamp> {
        self.expires_at.as_ref()
    }

    pub fn revoked_at(&self) -> Option<&Timestamp> {
        self.revoked_at.as_ref()
    }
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
