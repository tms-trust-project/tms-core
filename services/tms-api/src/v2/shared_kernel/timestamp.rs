use chrono::{DateTime, Utc};

#[derive(Clone, Debug)]
pub struct Timestamp(DateTime<Utc>);

impl Timestamp {
    pub fn into_inner(&self) -> DateTime<Utc> {
        self.0.clone()
    }
}