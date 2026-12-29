use crate::v2::domain::entities::access_token::{AuthorizationTokenSet, RefreshToken};

pub struct AccessTokenRefresher {}

impl AccessTokenRefresher {
    pub fn refresh(&self, refresh_token: RefreshToken) -> AuthorizationTokenSet {
        todo!();
    }
}