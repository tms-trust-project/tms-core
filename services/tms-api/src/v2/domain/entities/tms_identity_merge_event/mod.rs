use uuid::Uuid;

use crate::v2::shared_kernel::{identifiers::TmsIdentityId, timestamp::Timestamp};

pub struct TmsIdentityMergeEvent {
    id: TmsIdentityMergeEventId,
    surviving_identity: TmsIdentityId,
    retired_identity: TmsIdentityId,
    merged_at: Timestamp
}

impl TmsIdentityMergeEvent {
    pub fn id(&self) -> &TmsIdentityMergeEventId {
        &self.id
    }

    pub fn surviving_identity(&self) -> &TmsIdentityId {
        &self.surviving_identity
    }

    pub fn retired_identity(&self) -> &TmsIdentityId {
        &self.retired_identity
    }

    pub fn merged_at(&self) -> &Timestamp {
        &self.merged_at
    }
}

pub struct TmsIdentityMergeEventId(Uuid);

impl TmsIdentityMergeEventId {
    pub fn into_inner(&self) -> Uuid {
        self.0
    }
}

#[cfg(test)]
#[path = "tms_identity_merge_event.test.rs"]
mod tms_identity_merge_event_test;
