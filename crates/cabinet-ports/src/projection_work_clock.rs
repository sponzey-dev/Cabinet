/// Supplies one immutable timestamp when canonical projection work is enqueued.
pub trait ProjectionWorkClock {
    fn now_epoch_ms(&self) -> Result<u64, ProjectionWorkClockError>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectionWorkClockError {
    Unavailable,
    InvalidTime,
}
