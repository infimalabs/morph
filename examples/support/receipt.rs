//! One fixed epoch, one post and withdrawal bit per actor. The marked
//! inputs are immutable; this word publishes no separately written data.
#[cfg(target_has_atomic = "64")]
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Return both snapshots at the same atomic operation, even on a retry.
#[cfg(target_has_atomic = "64")]
pub fn record(word: &AtomicU64, event: u64) -> (u64, u64) {
    let before = word.fetch_or(event, Relaxed);
    (before, before | event)
}

/// Low bits post, high bits withdraw. Withdrawal wins in either order.
pub fn live(word: u64) -> u32 {
    word as u32 & !((word >> 32) as u32)
}
