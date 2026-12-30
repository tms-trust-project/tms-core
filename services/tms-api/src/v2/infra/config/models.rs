pub struct BootstrapConfig {
    admins: Vec<Identity>,
    identity_providers: Vec<IdentityProvider>,
    authorization_servers: Vec<AuthorizationServer>,
    resource_providers: Vec<ResourceProvider>,
    application_clients: Vec<ApplicationClient>
}

pub struct Identity {
    issuer: String,
    subject: String,
}


pub struct IdentityProvider {}

pub struct AuthorizationServer {}

pub struct ResourceProvider {}

pub struct ApplicationClient {}