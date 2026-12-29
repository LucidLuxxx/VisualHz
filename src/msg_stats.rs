//! Counts the messages the window thread takes from its queue, to locate stalls.
//!
//! During a slow frame, a short longest gap means the thread kept handling messages
//! while repaints waited. A long gap means the thread was stuck in one place.

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

static MESSAGES: AtomicU64 = AtomicU64::new(0);
static MOUSE_MOVES: AtomicU64 = AtomicU64::new(0);
static MAX_GAP_US: AtomicU64 = AtomicU64::new(0);

#[derive(Debug, PartialEq)]
pub struct Stats {
    pub messages: u64,
    pub mouse_moves: u64,
    /// Longest time between two messages.
    pub max_gap_us: u64,
}

pub fn record(mouse_move: bool, gap_us: u64) {
    MESSAGES.fetch_add(1, Relaxed);
    MOUSE_MOVES.fetch_add(u64::from(mouse_move), Relaxed);
    MAX_GAP_US.fetch_max(gap_us, Relaxed);
}

/// Returns the counts since the last call and starts again from zero.
pub fn take() -> Stats {
    Stats {
        messages: MESSAGES.swap(0, Relaxed),
        mouse_moves: MOUSE_MOVES.swap(0, Relaxed),
        max_gap_us: MAX_GAP_US.swap(0, Relaxed),
    }
}
