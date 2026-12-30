use uuid::Uuid;

use crate::v2::shared_kernel::timestamp::Timestamp;

use crate::v2::domain::entities::authorization_server::AuthorizationServerId;

#[derive(Clone, Debug)]
pub struct AuthorizationEvent {
    id: AuthorizationEventId,
    authorization_server_id: AuthorizationServerId,
    event_type: AuthorizationEventType,
    outcome: AuthorizationEventOutcome,
    occurred_at: Timestamp,
}

impl AuthorizationEvent {
    pub fn id(&self) -> &AuthorizationEventId {
        &self.id
    }

    pub fn authorization_server_id(&self) -> &AuthorizationServerId {
        &self.authorization_server_id
    }

    pub fn event_type(&self) -> &AuthorizationEventType {
        &self.event_type
    }

    pub fn outcome(&self) -> &AuthorizationEventOutcome {
        &self.outcome
    }

    pub fn occurred_at(&self) -> &Timestamp {
        &self.occurred_at
    }
}

#[derive(Clone, Debug)]
pub struct AuthorizationEventId(Uuid);

impl AuthorizationEventId {
    pub fn into_inner(&self) -> Uuid {
        self.0
    }
}

#[derive(Clone, Debug)]
pub enum AuthorizationEventType {
    Login
}

#[derive(Clone, Debug)]
pub enum AuthorizationEventOutcome {
    Success,
    Failed { reason: String }
}

#[cfg(test)]
#[path = "authorization_event.test.rs"]
mod authorization_event_test;
