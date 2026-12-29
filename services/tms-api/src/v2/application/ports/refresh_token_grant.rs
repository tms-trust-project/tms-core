use crate::v2::domain::entities::access_token::AccessToken;
use crate::v2::domain::entities::refresh_token_grant::RefreshTokenGrantId;

#[async_trait::async_trait]
pub trait RefreshTokenGrantRepository: Send + Sync {
    async fn get_by_token_id(id: RefreshTokenGrantId) -> Option<AccessToken>;
}