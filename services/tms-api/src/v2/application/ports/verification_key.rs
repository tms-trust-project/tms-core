use crate::v2::application::models::signing_keys::SigningKeyPairId;

#[async_trait::async_trait]
pub trait VerificationKeyRepository: Send + Sync {
    async fn get_by_key_id(kid: SigningKeyPairId) -> String;
}