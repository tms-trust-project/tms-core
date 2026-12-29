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

#[derive(Clone, Debug)]
pub struct IdentitySources {
    identity_provider_ids: HashSet<IdentityProviderId>,
    authorization_server_ids: HashSet<AuthorizationServerId>,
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
