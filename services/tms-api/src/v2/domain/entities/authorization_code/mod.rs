use crate::v2::application::ports::sercret_hasher::{SecretHasher, SecretHasherError};

#[derive(Clone)]
pub struct AuthorizationCodeValue(String);

impl AuthorizationCodeValue {
    pub fn into_inner(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for AuthorizationCodeValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("AuthorizationCodeValue([REDACTED])")
    }
}

#[derive(Clone, Debug)]
pub struct HashedAuthorizationCodeValue([u8; 32]);

impl HashedAuthorizationCodeValue {
    pub async fn try_from_value(
        code: &AuthorizationCodeValue,
        hasher: &dyn SecretHasher
    ) -> Result<Self, SecretHasherError> {
        Ok(Self(hasher.hash(code.into_inner()).await?))
    }
}

#[cfg(test)]
#[path = "authorization_code.test.rs"]
mod authorization_code_test;
