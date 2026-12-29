use chrono::{DateTime, TimeDelta, Utc};
use thiserror::Error;

#[derive(Clone, Debug)]
pub struct Timestamp(DateTime<Utc>);

impl Timestamp {
    pub fn into_inner(&self) -> DateTime<Utc> {
        self.0.clone()
    }

    pub fn now() -> Self {
        let now: DateTime<Utc> = Utc::now();
        Self(now)
    }

    pub fn new_from_offset_minutes(start: &Timestamp, minutes: u32) -> Result<Timestamp, TimestampError> {
        start
            .into_inner()
            .checked_add_signed(TimeDelta::minutes(i64::from(minutes)))
            .map(Timestamp::from)
            .ok_or(TimestampError::Overflow)
    }


    pub fn is_before(&self, ts: Timestamp) -> bool {
        let remaining = self.into_inner() - ts.into_inner();
        remaining < TimeDelta::zero()
    }
}

impl From<DateTime<Utc>> for Timestamp {
    fn from(value: DateTime<Utc>) -> Self {
        Timestamp(value)
    }
}

#[derive(Debug, Clone, Error)]
pub enum TimestampError {
    #[error("Timestamp overflow")]
    Overflow
}