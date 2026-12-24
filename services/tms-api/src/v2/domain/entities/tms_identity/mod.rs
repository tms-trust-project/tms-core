use crate::v2::shared_kernel::identifiers::TmsIdentityId;
use crate::v2::shared_kernel::timestamp::Timestamp;

pub struct TmsIdentity {
    id: TmsIdentityId,
    enabled: bool,
    created_at: Timestamp,
    updated_at: Timestamp,
}