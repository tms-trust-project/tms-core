pub struct SigningKeyPairId(String);

impl SigningKeyPairId {
    pub fn into_inner(&self) -> &str {
        &self.0
    }
}