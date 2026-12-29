pub struct AccessToken(String);

impl AccessToken {
    pub fn into_inner(&self) -> &str {
        &self.0
    }
}

pub struct RefreshToken(String);

impl RefreshToken {
    pub fn into_inner(&self) -> &str {
        &self.0
    }
}

pub struct AuthorizationTokenSet {
    access_token: AccessToken,
    refresh_token: RefreshToken,
}

#[cfg(test)]
#[path = "access_token.test.rs"]
mod access_token_test;
