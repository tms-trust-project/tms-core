#[derive(Clone, Debug)]
pub struct TmsIdentityId(String);

impl TmsIdentityId {
    pub fn into_inner(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug)]
pub struct OauthClientId(String);

impl OauthClientId {
    pub fn into_inner(&self) -> String {
        self.0.clone()
    }
}