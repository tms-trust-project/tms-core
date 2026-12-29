use crate::v2::shared_kernel::identifiers::TmsIdentityId;
use crate::v2::shared_kernel::timestamp::Timestamp;

#[derive(Clone, Debug)]
pub struct TmsIdentity {
    id: TmsIdentityId,
    enabled: bool,
    merged_into_tms_identity_id: Option<TmsIdentityId>,
    created_at: Timestamp,
    updated_at: Timestamp,
    merged_at: Option<Timestamp>,
}

impl TmsIdentity {
    pub fn id(&self) -> &TmsIdentityId {
        &self.id
    }

    pub fn enabled(&self) -> bool {
        self.enabled
    }

    pub fn disabled(&self) -> bool {
        !self.enabled
    }

    pub fn merged_into_tms_identity_id(&self) -> Option<&TmsIdentityId> {
        self.merged_into_tms_identity_id.as_ref()
    }

    pub fn created_at(&self) -> &Timestamp {
        &self.created_at
    }

    pub fn updated_at(&self) -> &Timestamp {
        &self.updated_at
    }

    pub fn merged_at(&self) -> Option<&Timestamp> {
        self.merged_at.as_ref()
    }
}

#[cfg(test)]
#[path = "tms_identity.test.rs"]
mod tms_identity_test;
