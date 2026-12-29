use thiserror::Error;

#[async_trait::async_trait]
pub trait SecretHasher: Send + Sync {
    async fn hash(&self, secret: &str) -> Result<[u8; 32], SecretHasherError>;
}

#[derive(Clone, Debug, Error)]
pub enum SecretHasherError {
    #[error("Internal error")]
    Internal
}



