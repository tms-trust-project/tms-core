use uuid::Uuid;

use crate::v2::shared_kernel::identifiers::TmsIdentityId;

#[derive(Clone, Debug)]
pub struct ApplicationClient {
    id: ApplicationClientId,
    name: String,
    description: String,
    enabled: bool,
}

#[derive(Clone, Debug)]
pub struct ApplicationClientId(Uuid);

impl ApplicationClientId {
    pub fn into_inner(&self) -> Uuid {
        self.0
    }
}

#[derive(Clone, Debug)]
pub struct ApplicationClientOwner {
    application_client_id: ApplicationClientId,
    tms_identity_id: TmsIdentityId,
}

#[derive(Clone, Debug)]
pub struct ApplicationClientSecret {
    id: ApplicationClientSecretId,
    application_client_id: ApplicationClientId,
    secret_hash: String,
    description: String,
}

#[derive(Clone, Debug)]
pub struct ApplicationClientSecretId(Uuid);

impl ApplicationClientSecretId {
    pub fn into_inner(&self) -> Uuid {
        self.0
    }
}

#[derive(Clone, Debug)]
pub struct RedirectUri {
    id: RedirectUriId,
    application_client_id: ApplicationClientId,
    description: Option<String>,
    url: String,
    enabled: bool,
}

#[derive(Clone, Debug)]
pub struct RedirectUriId(Uuid);

impl RedirectUriId {
    pub fn into_inner(&self) -> Uuid {
        self.0
    }
}