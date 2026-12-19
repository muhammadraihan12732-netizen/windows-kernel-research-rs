//! Cooperative cancellation flag.

use std::sync::atomic::{AtomicBool, Ordering};

/// A thread-safe cancellation flag shared with long-running work.
///
/// Long-running operations should poll [`CancellationFlag::is_cancelled`] at
/// safe checkpoints and return [`kernellab_contracts::AppError::Cancelled`].
#[derive(Debug, Default)]
pub struct CancellationFlag {
    cancelled: AtomicBool,
}

impl CancellationFlag {
    pub fn new() -> Self {
        Self {
            cancelled: AtomicBool::new(false),
        }
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flag_starts_false_and_can_be_cancelled() {
        let flag = CancellationFlag::new();
        assert!(!flag.is_cancelled());
        flag.cancel();
        assert!(flag.is_cancelled());
    }
}
