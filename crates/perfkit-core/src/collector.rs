// SPDX-License-Identifier: MIT OR Apache-2.0
//! Zero-allocation bounded collector for `LIGHT` and `FULL` modes.
//!
//! Uses pre-allocated inline arrays with atomic reservations so the hot path
//! performs zero dynamic allocations and never blocks on disk I/O.

use crate::abi::{InstrumentationMode, ScopeEvent};
use core::cell::UnsafeCell;
use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};

/// Pre-allocated fixed-capacity collector suitable for `#![no_std]` hot paths.
pub struct LightCollector<const MAX_EVENTS: usize, const MAX_COUNTERS: usize> {
    mode: AtomicU32,
    write_count: AtomicUsize,
    committed_count: AtomicUsize,
    dropped: AtomicU64,
    draining: AtomicBool,
    events: [UnsafeCell<ScopeEvent>; MAX_EVENTS],
    counters: [AtomicU64; MAX_COUNTERS],
}

// SAFETY: Slot access is synchronized by atomic index reservation (`write_count`),
// `draining` guard, and release/acquire publication (`committed_count`).
unsafe impl<const MAX_EVENTS: usize, const MAX_COUNTERS: usize> Sync
    for LightCollector<MAX_EVENTS, MAX_COUNTERS>
{
}

impl<const MAX_EVENTS: usize, const MAX_COUNTERS: usize> LightCollector<MAX_EVENTS, MAX_COUNTERS> {
    /// Create a collector with all buffers pre-allocated inline.
    pub const fn new(mode: InstrumentationMode) -> Self {
        Self {
            mode: AtomicU32::new(mode as u32),
            write_count: AtomicUsize::new(0),
            committed_count: AtomicUsize::new(0),
            dropped: AtomicU64::new(0),
            draining: AtomicBool::new(false),
            events: [const { UnsafeCell::new(ScopeEvent::EMPTY) }; MAX_EVENTS],
            counters: [const { AtomicU64::new(0) }; MAX_COUNTERS],
        }
    }

    #[inline]
    pub fn mode(&self) -> InstrumentationMode {
        InstrumentationMode::from_u32(self.mode.load(Ordering::Relaxed))
            .unwrap_or(InstrumentationMode::Off)
    }

    #[inline]
    pub fn set_mode(&self, mode: InstrumentationMode) {
        self.mode.store(mode as u32, Ordering::Release);
    }

    #[inline]
    pub fn capacity(&self) -> usize {
        MAX_EVENTS
    }

    #[inline]
    pub fn counter_capacity(&self) -> usize {
        MAX_COUNTERS
    }

    #[inline]
    pub fn dropped_events(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn recorded_events(&self) -> usize {
        self.committed_count.load(Ordering::Acquire).min(MAX_EVENTS)
    }

    /// Record a completed scope without heap allocation. Drops cleanly when full
    /// or while a drain is in progress, incrementing [`Self::dropped_events`].
    #[inline]
    pub fn record_scope(&self, scope_id: u32, start_ns: u64, end_ns: u64, thread_id: u32) -> bool {
        if self.mode() == InstrumentationMode::Off {
            return false;
        }
        if self.draining.load(Ordering::Acquire) {
            self.dropped.fetch_add(1, Ordering::Relaxed);
            return false;
        }
        let idx = self.write_count.fetch_add(1, Ordering::AcqRel);
        if idx >= MAX_EVENTS {
            self.dropped.fetch_add(1, Ordering::Relaxed);
            return false;
        }
        // SAFETY: `idx` is uniquely claimed by this producer and `< MAX_EVENTS`.
        unsafe {
            *self.events[idx].get() = ScopeEvent {
                scope_id,
                thread_id,
                start_ns,
                end_ns,
                flags: 0,
                _reserved: 0,
            };
        }
        self.committed_count.fetch_add(1, Ordering::Release);
        true
    }

    /// Atomically add `delta` to a pre-allocated counter slot.
    #[inline]
    pub fn add_counter(&self, counter_id: usize, delta: u64) -> bool {
        if self.mode() == InstrumentationMode::Off {
            return false;
        }
        let Some(slot) = self.counters.get(counter_id) else {
            return false;
        };
        slot.fetch_add(delta, Ordering::Relaxed);
        true
    }

    #[inline]
    pub fn counter_value(&self, counter_id: usize) -> Option<u64> {
        self.counters
            .get(counter_id)
            .map(|slot| slot.load(Ordering::Relaxed))
    }

    /// Drain recorded events into caller-owned storage and reset the buffer.
    /// Intended for off-hot-path flush (e.g., frame boundary or shutdown).
    pub fn drain_scopes(&self, out: &mut [ScopeEvent]) -> usize {
        if self
            .draining
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return 0;
        }
        let committed = self.committed_count.load(Ordering::Acquire).min(MAX_EVENTS);
        let to_copy = committed.min(out.len());
        for (dst, slot) in out.iter_mut().take(to_copy).zip(self.events.iter()) {
            // SAFETY: `draining` prevents concurrent writes into `0..committed`.
            *dst = unsafe { *slot.get() };
        }
        self.write_count.store(0, Ordering::Release);
        self.committed_count.store(0, Ordering::Release);
        self.draining.store(false, Ordering::Release);
        to_copy
    }
}

/// RAII scope guard for Rust callers using a caller-supplied clock function.
pub struct ScopeGuard<'a, const MAX_EVENTS: usize, const MAX_COUNTERS: usize> {
    collector: &'a LightCollector<MAX_EVENTS, MAX_COUNTERS>,
    clock_ns: fn() -> u64,
    scope_id: u32,
    thread_id: u32,
    start_ns: u64,
    active: bool,
}

impl<'a, const MAX_EVENTS: usize, const MAX_COUNTERS: usize>
    ScopeGuard<'a, MAX_EVENTS, MAX_COUNTERS>
{
    #[inline]
    pub fn enter(
        collector: &'a LightCollector<MAX_EVENTS, MAX_COUNTERS>,
        clock_ns: fn() -> u64,
        scope_id: u32,
        thread_id: u32,
    ) -> Self {
        let active = collector.mode() != InstrumentationMode::Off;
        let start_ns = if active { clock_ns() } else { 0 };
        Self {
            collector,
            clock_ns,
            scope_id,
            thread_id,
            start_ns,
            active,
        }
    }
}

impl<const MAX_EVENTS: usize, const MAX_COUNTERS: usize> Drop
    for ScopeGuard<'_, MAX_EVENTS, MAX_COUNTERS>
{
    #[inline]
    fn drop(&mut self) {
        if self.active {
            let end_ns = (self.clock_ns)();
            self.collector
                .record_scope(self.scope_id, self.start_ns, end_ns, self.thread_id);
        }
    }
}
