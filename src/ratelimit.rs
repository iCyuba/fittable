use std::collections::VecDeque;

use chrono::{DateTime, Duration, Utc};
use thiserror::Error;
use tracing::{error, trace};

pub struct RateLimit {
    max: usize,
    duration: Duration,
    queue: VecDeque<DateTime<Utc>>,
}

#[derive(Debug, Error, Clone, Copy)]
#[error("Rate limit exceeded")]
pub struct RateLimitError;

impl RateLimit {
    pub fn new(max: usize, duration: Duration) -> Self {
        Self {
            max,
            duration,
            queue: VecDeque::with_capacity(max),
        }
    }

    pub fn try_use(&mut self) -> Result<DateTime<Utc>, RateLimitError> {
        let now = Utc::now();

        while let Some(&front) = self.queue.front() {
            if now - front >= self.duration {
                self.queue.pop_front();
            } else {
                break;
            }
        }

        if self.queue.len() >= self.max {
            error!(queue = ?&self.queue, "rate limit exceeded");

            return Err(RateLimitError);
        }

        self.queue.push_back(now);

        trace!(remaining = self.max - self.queue.len(), "rate limit");

        Ok(now)
    }
}
