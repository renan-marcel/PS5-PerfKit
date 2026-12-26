// SPDX-License-Identifier: MIT OR Apache-2.0
//! Lock-free `#![no_std]` per-producer tracing runtime (`05-TRACE`).
//!
//! Design invariants:
//! - Pre-allocated per-producer SPSC ring buffers (`ProducerRing<CAPACITY>`), power-of-two sized.
//! - Cache-line padded cursors (`#[repr(align(64))]`) to avoid false sharing between producer & drainer.
//! - Zero text formatting, zero locks, zero heap allocations, and zero I/O in hot path.
//! - Explicit sequence numbers, frame, slot, static name IDs, and declared drop counters.
//! - Collector failure / full buffer / disconnected consumer NEVER stalls or panics the game.
//! - Three runtime modes: `Off`, `Summary`, and `Full`.

#![no_std]

pub mod cpu;
pub mod freeze;
pub mod gpu;
pub mod memory;

use core::cell::UnsafeCell;
use core::mem::{align_of, size_of};
use core::sync::atomic::{AtomicBool, AtomicU8, AtomicU64, AtomicUsize, Ordering};

/// Runtime tracing mode.
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TraceMode {
    /// Completely disabled in hot path.
    Off = 0,
    /// Aggregate summary counters only (no per-event ring writes).
    Summary = 1,
    /// Full binary timeline per producer + summary counters.
    Full = 2,
}

impl TraceMode {
    #[inline]
    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::Off),
            1 => Some(Self::Summary),
            2 => Some(Self::Full),
            _ => None,
        }
    }
}

/// Binary event kind stored inside [`TraceRecord`].
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RecordKind {
    FrameBegin = 0,
    FrameEnd = 1,
    ScopeBegin = 2,
    ScopeEnd = 3,
    WaitBegin = 4,
    WaitEnd = 5,
    GpuPass = 6,
    Counter = 7,
    Memory = 8,
    Heartbeat = 9,
    Marker = 10,
}

impl RecordKind {
    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::FrameBegin),
            1 => Some(Self::FrameEnd),
            2 => Some(Self::ScopeBegin),
            3 => Some(Self::ScopeEnd),
            4 => Some(Self::WaitBegin),
            5 => Some(Self::WaitEnd),
            6 => Some(Self::GpuPass),
            7 => Some(Self::Counter),
            8 => Some(Self::Memory),
            9 => Some(Self::Heartbeat),
            10 => Some(Self::Marker),
            _ => None,
        }
    }
}

/// Outcome of attempting to push a record on the hot path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordOutcome {
    Recorded,
    SummaryOnly,
    Disabled,
    FullDropped,
    Disconnected,
}

/// Compact fixed-size binary trace record (40 bytes, 8-byte aligned).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TraceRecord {
    pub sequence: u64,
    pub timestamp_ticks: u64,
    pub value: u64,
    pub frame: u32,
    pub task_id: u32,
    pub producer_id: u16,
    pub name_id: u16,
    pub slot: u8,
    pub kind: u8,
    pub flags: u8,
    pub _pad: u8,
}

impl TraceRecord {
    pub const EMPTY: Self = Self {
        sequence: 0,
        timestamp_ticks: 0,
        value: 0,
        frame: 0,
        task_id: 0,
        producer_id: 0,
        name_id: 0,
        slot: 0,
        kind: 0,
        flags: 0,
        _pad: 0,
    };
}

const _: () = {
    assert!(size_of::<TraceRecord>() == 40);
    assert!(align_of::<TraceRecord>() == 8);
};

/// Static dictionary mapping compact `u16` IDs to `'static` names (zero heap).
pub struct StaticNameTable<const MAX_NAMES: usize> {
    names: [&'static str; MAX_NAMES],
    len: usize,
}

impl<const MAX_NAMES: usize> StaticNameTable<MAX_NAMES> {
    pub const fn new() -> Self {
        Self {
            names: [""; MAX_NAMES],
            len: 0,
        }
    }

    /// Register a static name and return its compact `u16` ID, or `None` if full.
    pub fn register(&mut self, name: &'static str) -> Option<u16> {
        // Deduplicate existing static names cleanly.
        for i in 0..self.len {
            if self.names[i] == name {
                return u16::try_from(i).ok();
            }
        }
        if self.len >= MAX_NAMES {
            return None;
        }
        let id = u16::try_from(self.len).ok()?;
        self.names[self.len] = name;
        self.len += 1;
        Some(id)
    }

    #[inline]
    pub fn get(&self, id: u16) -> Option<&'static str> {
        let idx = usize::from(id);
        if idx < self.len {
            Some(self.names[idx])
        } else {
            None
        }
    }

    #[inline]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[inline]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }
}

impl<const MAX_NAMES: usize> Default for StaticNameTable<MAX_NAMES> {
    fn default() -> Self {
        Self::new()
    }
}

/// Summary statistics bucket updated atomically in `Summary` and `Full` modes.
#[derive(Debug)]
pub struct SummaryBucket {
    count: AtomicU64,
    sum: AtomicU64,
    max: AtomicU64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SummarySnapshot {
    pub count: u64,
    pub sum: u64,
    pub max: u64,
}

impl SummaryBucket {
    pub const fn new() -> Self {
        Self {
            count: AtomicU64::new(0),
            sum: AtomicU64::new(0),
            max: AtomicU64::new(0),
        }
    }

    #[inline]
    pub fn record(&self, value: u64) {
        self.count.fetch_add(1, Ordering::Relaxed);
        self.sum.fetch_add(value, Ordering::Relaxed);
        self.max.fetch_max(value, Ordering::Relaxed);
    }

    #[inline]
    pub fn snapshot(&self) -> SummarySnapshot {
        SummarySnapshot {
            count: self.count.load(Ordering::Relaxed),
            sum: self.sum.load(Ordering::Relaxed),
            max: self.max.load(Ordering::Relaxed),
        }
    }

    #[inline]
    pub fn reset(&self) {
        self.count.store(0, Ordering::Relaxed);
        self.sum.store(0, Ordering::Relaxed);
        self.max.store(0, Ordering::Relaxed);
    }
}

impl Default for SummaryBucket {
    fn default() -> Self {
        Self::new()
    }
}

#[repr(align(64))]
struct CachePaddedUsize(AtomicUsize);

#[repr(align(64))]
struct CachePaddedU64(AtomicU64);

/// Result of draining a [`ProducerRing`] off the hot path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrainReport {
    pub drained: usize,
    pub total_dropped: u64,
    pub dropped_since_last_drain: u64,
    pub disconnected: bool,
}

/// Lock-free pre-allocated SPSC ring buffer for one producer thread.
///
/// `CAPACITY` must be a power of two `>= 2`. Only one producer thread calls
/// `push_*`, and only one consumer thread calls `drain`.
pub struct ProducerRing<const CAPACITY: usize, const SUMMARY_SLOTS: usize = 64> {
    producer_id: u16,
    mode: AtomicU8,
    disconnected: AtomicBool,
    write_pos: CachePaddedUsize,
    read_pos: CachePaddedUsize,
    sequence: CachePaddedU64,
    dropped: CachePaddedU64,
    last_reported_dropped: AtomicU64,
    slots: [UnsafeCell<TraceRecord>; CAPACITY],
    summaries: [SummaryBucket; SUMMARY_SLOTS],
}

// SAFETY: SPSC protocol guarantees the producer only writes to `slots[write_pos & mask]`
// when `(write_pos - read_pos) < CAPACITY` and publishes with Release; the consumer
// acquires `write_pos` before reading `slots[read_pos & mask]` and publishes `read_pos`
// with Release.
unsafe impl<const CAPACITY: usize, const SUMMARY_SLOTS: usize> Sync
    for ProducerRing<CAPACITY, SUMMARY_SLOTS>
{
}

impl<const CAPACITY: usize, const SUMMARY_SLOTS: usize> ProducerRing<CAPACITY, SUMMARY_SLOTS> {
    pub const fn new(producer_id: u16, mode: TraceMode) -> Self {
        assert!(CAPACITY >= 2 && CAPACITY.is_power_of_two());
        Self {
            producer_id,
            mode: AtomicU8::new(mode as u8),
            disconnected: AtomicBool::new(false),
            write_pos: CachePaddedUsize(AtomicUsize::new(0)),
            read_pos: CachePaddedUsize(AtomicUsize::new(0)),
            sequence: CachePaddedU64(AtomicU64::new(0)),
            dropped: CachePaddedU64(AtomicU64::new(0)),
            last_reported_dropped: AtomicU64::new(0),
            slots: [const { UnsafeCell::new(TraceRecord::EMPTY) }; CAPACITY],
            summaries: [const { SummaryBucket::new() }; SUMMARY_SLOTS],
        }
    }

    #[inline]
    pub const fn producer_id(&self) -> u16 {
        self.producer_id
    }

    #[inline]
    pub const fn capacity(&self) -> usize {
        CAPACITY
    }

    #[inline]
    pub fn mode(&self) -> TraceMode {
        TraceMode::from_u8(self.mode.load(Ordering::Relaxed)).unwrap_or(TraceMode::Off)
    }

    #[inline]
    pub fn set_mode(&self, mode: TraceMode) {
        self.mode.store(mode as u8, Ordering::Release);
    }

    /// Mark consumer/collector disconnected. Subsequent hot-path pushes fail fast
    /// without blocking and count toward declared drops.
    #[inline]
    pub fn disconnect(&self) {
        self.disconnected.store(true, Ordering::Release);
    }

    #[inline]
    pub fn reconnect(&self) {
        self.disconnected.store(false, Ordering::Release);
    }

    #[inline]
    pub fn is_disconnected(&self) -> bool {
        self.disconnected.load(Ordering::Acquire)
    }

    #[inline]
    pub fn dropped_total(&self) -> u64 {
        self.dropped.0.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn summary(&self, name_id: u16) -> Option<SummarySnapshot> {
        self.summaries
            .get(usize::from(name_id))
            .map(SummaryBucket::snapshot)
    }

    /// Hot-path event push. Zero locks, zero allocations, zero formatting, zero I/O.
    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub fn push(
        &self,
        kind: RecordKind,
        name_id: u16,
        frame: u32,
        slot: u8,
        task_id: u32,
        timestamp_ticks: u64,
        value: u64,
    ) -> RecordOutcome {
        let mode = self.mode();
        if mode == TraceMode::Off {
            return RecordOutcome::Disabled;
        }
        if self.disconnected.load(Ordering::Acquire) {
            self.dropped.0.fetch_add(1, Ordering::Relaxed);
            return RecordOutcome::Disconnected;
        }
        if let Some(bucket) = self.summaries.get(usize::from(name_id)) {
            bucket.record(value);
        }
        if mode == TraceMode::Summary {
            return RecordOutcome::SummaryOnly;
        }

        let w = self.write_pos.0.load(Ordering::Relaxed);
        let r = self.read_pos.0.load(Ordering::Acquire);
        if w.wrapping_sub(r) >= CAPACITY {
            self.dropped.0.fetch_add(1, Ordering::Relaxed);
            return RecordOutcome::FullDropped;
        }

        let seq = self.sequence.0.fetch_add(1, Ordering::Relaxed);
        let idx = w & (CAPACITY - 1);
        // SAFETY: SPSC producer owns slot `idx` while `w - r < CAPACITY`.
        unsafe {
            *self.slots[idx].get() = TraceRecord {
                sequence: seq,
                timestamp_ticks,
                value,
                frame,
                task_id,
                producer_id: self.producer_id,
                name_id,
                slot,
                kind: kind as u8,
                flags: 0,
                _pad: 0,
            };
        }
        self.write_pos.0.store(w.wrapping_add(1), Ordering::Release);
        RecordOutcome::Recorded
    }

    /// Drain available records into caller-provided buffer (called off the hot path).
    pub fn drain(&self, out: &mut [TraceRecord]) -> DrainReport {
        let mut r = self.read_pos.0.load(Ordering::Relaxed);
        let w = self.write_pos.0.load(Ordering::Acquire);
        let available = w.wrapping_sub(r).min(CAPACITY);
        let count = available.min(out.len());

        for dst in out.iter_mut().take(count) {
            let idx = r & (CAPACITY - 1);
            // SAFETY: Consumer acquired `write_pos`, so slots `r..w` are initialized and immutable.
            *dst = unsafe { *self.slots[idx].get() };
            r = r.wrapping_add(1);
        }
        if count > 0 {
            self.read_pos.0.store(r, Ordering::Release);
        }

        let total_dropped = self.dropped.0.load(Ordering::Acquire);
        let prev_dropped = self
            .last_reported_dropped
            .swap(total_dropped, Ordering::AcqRel);
        DrainReport {
            drained: count,
            total_dropped,
            dropped_since_last_drain: total_dropped.saturating_sub(prev_dropped),
            disconnected: self.disconnected.load(Ordering::Acquire),
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::*;
    use std::vec;

    #[test]
    fn wrap_slow_consumer_declared_loss_and_disconnect() {
        let mut dict: StaticNameTable<8> = StaticNameTable::new();
        let id_work = dict.register("frame_work").unwrap();
        assert_eq!(dict.register("frame_work"), Some(id_work));
        assert_eq!(dict.get(id_work), Some("frame_work"));

        let ring: ProducerRing<4, 8> = ProducerRing::new(1, TraceMode::Full);

        // Fill capacity (4) + 3 overflow drops (slow consumer).
        for i in 0..7u64 {
            let out = ring.push(RecordKind::Marker, id_work, i as u32, 0, 0, i * 100, i);
            if i < 4 {
                assert_eq!(out, RecordOutcome::Recorded);
            } else {
                assert_eq!(out, RecordOutcome::FullDropped);
            }
        }
        assert_eq!(ring.dropped_total(), 3);

        // Drain 2, then push 2 more to force wraparound across index 0.
        let mut buf = [TraceRecord::EMPTY; 4];
        let d1 = ring.drain(&mut buf[..2]);
        assert_eq!(d1.drained, 2);
        assert_eq!(d1.dropped_since_last_drain, 3);
        assert_eq!((buf[0].sequence, buf[1].sequence), (0, 1));

        assert_eq!(
            ring.push(RecordKind::Marker, id_work, 10, 1, 5, 1000, 10),
            RecordOutcome::Recorded
        );
        assert_eq!(
            ring.push(RecordKind::Marker, id_work, 11, 1, 5, 1100, 11),
            RecordOutcome::Recorded
        );

        let d2 = ring.drain(&mut buf);
        assert_eq!(d2.drained, 4);
        assert_eq!(d2.dropped_since_last_drain, 0);
        assert_eq!(
            [
                buf[0].sequence,
                buf[1].sequence,
                buf[2].sequence,
                buf[3].sequence
            ],
            [2, 3, 4, 5]
        );
        assert_eq!(buf[3].frame, 11);
        assert_eq!(buf[3].slot, 1);

        // Disconnect preserves game execution without stalling.
        ring.disconnect();
        assert_eq!(
            ring.push(RecordKind::Marker, id_work, 12, 0, 0, 1200, 12),
            RecordOutcome::Disconnected
        );
        let d3 = ring.drain(&mut buf);
        assert!(d3.disconnected);
        assert_eq!(d3.dropped_since_last_drain, 1);
    }

    #[test]
    fn off_summary_and_full_modes_behave_distinctly() {
        let ring: ProducerRing<8, 8> = ProducerRing::new(0, TraceMode::Off);
        assert_eq!(
            ring.push(RecordKind::Counter, 0, 1, 0, 0, 10, 50),
            RecordOutcome::Disabled
        );
        assert_eq!(ring.summary(0).unwrap().count, 0);

        ring.set_mode(TraceMode::Summary);
        assert_eq!(
            ring.push(RecordKind::Counter, 0, 1, 0, 0, 20, 50),
            RecordOutcome::SummaryOnly
        );
        assert_eq!(
            ring.summary(0).unwrap(),
            SummarySnapshot {
                count: 1,
                sum: 50,
                max: 50
            }
        );
        let mut buf = [TraceRecord::EMPTY; 4];
        assert_eq!(ring.drain(&mut buf).drained, 0);

        ring.set_mode(TraceMode::Full);
        assert_eq!(
            ring.push(RecordKind::Counter, 0, 2, 0, 0, 30, 80),
            RecordOutcome::Recorded
        );
        assert_eq!(
            ring.summary(0).unwrap(),
            SummarySnapshot {
                count: 2,
                sum: 130,
                max: 80
            }
        );
        assert_eq!(ring.drain(&mut buf).drained, 1);
    }

    #[test]
    fn concurrent_spsc_never_sees_torn_records() {
        let ring: ProducerRing<64, 8> = ProducerRing::new(3, TraceMode::Full);
        let total = 20_000u64;
        std::thread::scope(|s| {
            let producer = &ring;
            s.spawn(move || {
                for i in 0..total {
                    // Retry on full so consumer drains concurrently under load.
                    while producer.push(
                        RecordKind::ScopeEnd,
                        1,
                        i as u32,
                        (i % 2) as u8,
                        7,
                        i * 10,
                        i * 100,
                    ) == RecordOutcome::FullDropped
                    {
                        std::thread::yield_now();
                    }
                }
            });
            let mut seen = 0u64;
            let mut last_seq: Option<u64> = None;
            let mut batch = vec![TraceRecord::EMPTY; 32];
            while seen < total {
                let rep = ring.drain(&mut batch);
                for rec in &batch[..rep.drained] {
                    assert_eq!(rec.producer_id, 3);
                    assert_eq!(rec.timestamp_ticks, u64::from(rec.frame) * 10);
                    assert_eq!(rec.value, u64::from(rec.frame) * 100);
                    if let Some(prev) = last_seq {
                        assert_eq!(rec.sequence, prev + 1);
                    }
                    last_seq = Some(rec.sequence);
                    seen += 1;
                }
                if rep.drained == 0 {
                    std::thread::yield_now();
                }
            }
            assert_eq!(seen, total);
        });
    }
}
