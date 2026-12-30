use crate::v2::domain::entities::access_token_grant::AccessTokenId;
use crate::v2::domain::entities::application_client::ApplicationClientId;
use crate::v2::domain::entities::external_identity::ExternalIdentity;
use crate::v2::domain::entities::tms_identity::TmsIdentity;

pub struct SecurityContext {
    access_token_id: AccessTokenId,
    tms_identity: TmsIdentity,
    current_external_identity: ExternalIdentity,
    linked_external_identities: Vec<ExternalIdentity>,
    application_client_id: ApplicationClientId,
}

impl SecurityContext {
    pub fn new(
        access_token_id: AccessTokenId,
        tms_identity: TmsIdentity,
        current_external_identity: ExternalIdentity,
        linked_external_identities: Vec<ExternalIdentity>,
        application_client_id: ApplicationClientId,
    ) -> Self {
        Self {
            access_token_id,
            tms_identity,
            current_external_identity,
            linked_external_identities,
            application_client_id,
        }
    }

    pub fn access_token_id(&self) -> &AccessTokenId {
        &self.access_token_id
    }

    pub fn tms_identity(&self) -> &TmsIdentity {
        &self.tms_identity
    }

    pub fn current_external_identity(&self) -> &ExternalIdentity {
        &self.current_external_identity
    }

    pub fn linked_external_identities(&self) -> &[ExternalIdentity] {
        &self.linked_external_identities
    }

    pub fn application_client_id(&self) -> &ApplicationClientId {
        &self.application_client_id
    }
}
