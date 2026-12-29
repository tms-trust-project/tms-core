use crate::v2::domain::entities::access_token_grant::AccessTokenId;
use crate::v2::domain::entities::application_client::ApplicationClientId;
use crate::v2::domain::entities::external_identity::ExternalIdentity;
use crate::v2::domain::entities::tms_identity::TmsIdentity;

pub struct SecurityContext {
    access_token_id: AccessTokenId,
    tms_identity: TmsIdentity,
    external_identity: ExternalIdentity,
    application_client_id: ApplicationClientId,
}

impl SecurityContext {
    pub fn new(
        access_token_id: AccessTokenId,
        tms_identity: TmsIdentity,
        external_identity: ExternalIdentity,
        application_client_id: ApplicationClientId,
    ) -> Self {
        Self {
            access_token_id,
            tms_identity,
            external_identity,
            application_client_id,
        }
    }
}