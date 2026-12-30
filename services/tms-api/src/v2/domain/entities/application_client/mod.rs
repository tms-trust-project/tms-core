use uuid::Uuid;

use crate::v2::shared_kernel::identifiers::TmsIdentityId;

#[derive(Clone, Debug)]
pub struct ApplicationClient {
    id: ApplicationClientId,
    name: String,
    description: String,
    enabled: bool,
}

impl ApplicationClient {
    pub fn id(&self) -> &ApplicationClientId {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn disabled(&self) -> bool {
        !self.enabled
    }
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

impl ApplicationClientOwner {
    pub fn application_client_id(&self) -> &ApplicationClientId {
        &self.application_client_id
    }

    pub fn tms_identity_id(&self) -> &TmsIdentityId {
        &self.tms_identity_id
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

impl RedirectUri {
    pub fn id(&self) -> &RedirectUriId {
        &self.id
    }

    pub fn application_client_id(&self) -> &ApplicationClientId {
        &self.application_client_id
    }

    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    pub fn url(&self) -> &str {
        &self.url
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }
}

#[derive(Clone, Debug)]
pub struct RedirectUriId(Uuid);

impl RedirectUriId {
    pub fn into_inner(&self) -> Uuid {
        self.0
    }
}

#[cfg(test)]
#[path = "application_client.test.rs"]
mod application_client_test;
