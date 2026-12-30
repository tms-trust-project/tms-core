use std::collections::HashSet;

use uuid::Uuid;

use crate::v2::domain::entities::authorization_server::AuthorizationServerId;
use crate::v2::domain::entities::application_client::ApplicationClientId;
use crate::v2::domain::entities::identity_provider::IdentityProviderId;
use crate::v2::shared_kernel::timestamp::Timestamp;
use crate::v2::shared_kernel::identifiers::TmsIdentityId;

pub struct ResourceProvider {
    id: ResourceProviderId,
    name: String,
    description: Option<String>,
    trusted_authorization_servers: HashSet<AuthorizationServerId>,
    trusted_identity_provider_ids: HashSet<IdentityProviderId>,
    resource_server_ids: HashSet<ResourceServerId>,
    approved_application_client_ids: HashSet<ApplicationClientId>,
    created_at: Timestamp,
    updated_at: Option<Timestamp>,
}

impl ResourceProvider {
    pub fn id(&self) -> &ResourceProviderId {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    pub fn trusted_authorization_servers(&self) -> &HashSet<AuthorizationServerId> {
        &self.trusted_authorization_servers
    }

    pub fn trusted_identity_provider_ids(&self) -> &HashSet<IdentityProviderId> {
        &self.trusted_identity_provider_ids
    }

    pub fn resource_server_ids(&self) -> &HashSet<ResourceServerId> {
        &self.resource_server_ids
    }

    pub fn approved_application_client_ids(&self) -> &HashSet<ApplicationClientId> {
        &self.approved_application_client_ids
    }

    pub fn created_at(&self) -> &Timestamp {
        &self.created_at
    }

    pub fn updated_at(&self) -> Option<&Timestamp> {
        self.updated_at.as_ref()
    }
}

#[derive(Clone, Debug)]
pub struct IdentitySources {
    identity_provider_ids: HashSet<IdentityProviderId>,
    authorization_server_ids: HashSet<AuthorizationServerId>,
}

impl IdentitySources {
    pub fn identity_provider_ids(&self) -> &HashSet<IdentityProviderId> {
        &self.identity_provider_ids
    }

    pub fn authorization_server_ids(&self) -> &HashSet<AuthorizationServerId> {
        &self.authorization_server_ids
    }
}

#[derive(Clone, Debug)]
pub struct ResourceProviderId(Uuid);

impl ResourceProviderId {
    pub fn into_inner(&self) -> Uuid {
        self.0
    }
}

#[derive(Clone, Debug)]
pub struct ResourceServer {
    id: ResourceServerId,
    url: String,
    resource_server_trust_policy: ResourceServerTrustPolicy,
    resources: Vec<Resource>,
    created_at: Timestamp,
    updated_at: Option<Timestamp>,
}

impl ResourceServer {
    pub fn id(&self) -> &ResourceServerId {
        &self.id
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn resource_server_trust_policy(&self) -> &ResourceServerTrustPolicy {
        &self.resource_server_trust_policy
    }

    pub fn resources(&self) -> &[Resource] {
        &self.resources
    }

    pub fn created_at(&self) -> &Timestamp {
        &self.created_at
    }

    pub fn updated_at(&self) -> Option<&Timestamp> {
        self.updated_at.as_ref()
    }
}

#[derive(Clone, Debug)]
pub struct ResourceServerId(Uuid);

impl ResourceServerId {
    pub fn into_inner(&self) -> Uuid {
        self.0
    }
}

#[derive(Clone, Debug)]
pub enum ResourceServerTrustPolicy {
    /// Inherit all of the parent resource provider's identity providers and the
    /// authorization servers it explicitly enumerates
    Inherit,

    /// Inherit all identity providers and authorization servers except for those
    /// enumerated in the identity sources
    InheritRestrict(IdentitySources),

    /// Inherit all identity providers and authorization servers in addition to 
    /// those enumerated in the provided identity sources
    InheritExtend(IdentitySources),

    /// An explicit list of trusted identity sources irrespective of the identity
    /// providers and authroization servers enumerated by the parent resource proivder
    Explicit(IdentitySources)
}

/// Resource provider grants application clients the ability to assert a mapping 
/// between a tms_identity and a resource provider identity
#[derive(Clone, Debug)]
pub struct IdentityAssertionGrant {
    id: IdentityAssertionGrantId,
    resource_provider_id: ResourceProviderId,
    application_client_id: ApplicationClientId,
    granted_by: TmsIdentityId,
    granted_at: Timestamp,
    revoked: bool,
    revoked_by: Option<TmsIdentityId>,
    revoked_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Option<Timestamp>,
}

impl IdentityAssertionGrant {
    pub fn id(&self) -> &IdentityAssertionGrantId {
        &self.id
    }

    pub fn resource_provider_id(&self) -> &ResourceProviderId {
        &self.resource_provider_id
    }

    pub fn application_client_id(&self) -> &ApplicationClientId {
        &self.application_client_id
    }

    pub fn granted_by(&self) -> &TmsIdentityId {
        &self.granted_by
    }

    pub fn granted_at(&self) -> &Timestamp {
        &self.granted_at
    }

    pub fn revoked(&self) -> bool {
        self.revoked
    }

    pub fn revoked_by(&self) -> Option<&TmsIdentityId> {
        self.revoked_by.as_ref()
    }

    pub fn revoked_at(&self) -> Option<&Timestamp> {
        self.revoked_at.as_ref()
    }

    pub fn created_at(&self) -> &Timestamp {
        &self.created_at
    }

    pub fn updated_at(&self) -> Option<&Timestamp> {
        self.updated_at.as_ref()
    }
}

#[derive(Clone, Debug)]
pub struct IdentityAssertionGrantId(Uuid);

impl IdentityAssertionGrantId {
    pub fn into_inner(&self) -> Uuid {
        self.0
    }
}

#[derive(Clone, Debug)]
pub struct Resource {
    id: ResourceId,
    name: String,
    description: Option<String>,
}

impl Resource {
    pub fn id(&self) -> &ResourceId {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }
}

#[derive(Clone, Debug)]
pub struct ResourceId(Uuid);

impl ResourceId {
    pub fn into_inner(&self) -> Uuid {
        self.0
    }
}

#[cfg(test)]
#[path = "resource_provider.test.rs"]
mod resource_provider_test;
