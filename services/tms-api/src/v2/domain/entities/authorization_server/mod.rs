use uuid::Uuid;
use openidconnect::{IssuerUrl, JsonWebKeySetUrl, TokenUrl, AuthUrl};

use crate::v2::shared_kernel::identifiers::OauthClientId;

#[derive(Clone, Debug)]
pub struct AuthorizationServer {
    id: AuthorizationServerId,
    name: String,
    issuer: IssuerUrl,
    description: Option<String>,
    authorization_endpoint: AuthUrl,
    token_endpoint: TokenUrl,
    jwks_uri: JsonWebKeySetUrl,
    external_client: Option<ExternalClient>
}

impl AuthorizationServer {
    pub fn id(&self) -> &AuthorizationServerId {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn issuer(&self) -> &IssuerUrl {
        &self.issuer
    }

    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    pub fn authorization_endpoint(&self) -> &AuthUrl {
        &self.authorization_endpoint
    }

    pub fn token_endpoint(&self) -> &TokenUrl {
        &self.token_endpoint
    }

    pub fn jwks_uri(&self) -> &JsonWebKeySetUrl {
        &self.jwks_uri
    }

    pub fn external_client(&self) -> Option<&ExternalClient> {
        self.external_client.as_ref()
    }
}

#[derive(Clone, Debug)]
pub struct AuthorizationServerId(Uuid);

impl AuthorizationServerId {
    pub fn into_inner(&self) -> Uuid {
        self.0
    }
}

#[derive(Clone, Debug)]
pub struct ExternalClient {
    id: ExternalClientId,
    authorization_server_id: AuthorizationServerId,
    issued_client_id: OauthClientId,
    secrets: Vec<ExternalClientSecretId>,
}

impl ExternalClient {
    pub fn id(&self) -> &ExternalClientId {
        &self.id
    }

    pub fn authorization_server_id(&self) -> &AuthorizationServerId {
        &self.authorization_server_id
    }

    pub fn issued_client_id(&self) -> &OauthClientId {
        &self.issued_client_id
    }

    pub fn secrets(&self) -> &[ExternalClientSecretId] {
        &self.secrets
    }
}

#[derive(Clone, Debug)]
pub struct ExternalClientId(Uuid);

impl ExternalClientId {
    pub fn into_inner(&self) -> Uuid {
        self.0
    }
}

#[derive(Clone, Debug)]
pub struct ExternalClientSecret {
    id: ExternalClientSecretId,
    description: String,
    secret_reference: SecretRef,
}

impl ExternalClientSecret {
    pub fn id(&self) -> &ExternalClientSecretId {
        &self.id
    }

    pub fn description(&self) -> &str {
        &self.description
    }

    pub fn secret_reference(&self) -> &SecretRef {
        &self.secret_reference
    }
}

#[derive(Clone, Debug)]
pub struct ExternalClientSecretId(Uuid);

impl ExternalClientSecretId {
    pub fn into_inner(&self) -> Uuid {
        self.0
    }
}

#[derive(Clone, Debug)]
pub enum SecretRef {
    EnvVar(String)
}

#[cfg(test)]
#[path = "authorization_server.test.rs"]
mod authorization_server_test;
