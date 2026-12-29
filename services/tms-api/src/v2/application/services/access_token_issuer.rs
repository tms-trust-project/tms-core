use std::sync::Arc;

use crate::v2::domain::entities::access_token::AuthorizationTokenSet;
use crate::v2::application::ports::authorization_code_grant::AuthorizationCodeGrantRepository;
use crate::v2::domain::entities::authorization_code_grant::AuthorizationCodeGrant;

pub struct AccessTokenSetIssuer {
    authorization_code_grant_repo: Arc<dyn AuthorizationCodeGrantRepository>
}

impl AccessTokenSetIssuer {
    pub async fn issue_authorization_token_set(&self, auth_code_grant: AuthorizationCodeGrant) -> AuthorizationTokenSet {
        todo!();
    }
}