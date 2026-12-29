use crate::v2::shared_kernel::authorization::SecurityContext;
use crate::v2::domain::entities::access_token::AccessToken;

pub struct JwtTokenVerifier {

}

impl JwtTokenVerifier {
    pub fn verify(&self, jwt: AccessToken) -> SecurityContext {
        todo!();
    }
}