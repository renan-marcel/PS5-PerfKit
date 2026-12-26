// SPDX-License-Identifier: MIT OR Apache-2.0
//! Lock-free `#![no_std]` Freeze Watchdog & Event Journal (`10-FREEZE`).
//!
//! Guarantees:
//! - Lock-free ring buffer and atomic milestone counters (`started`, `recorded`,
//!   `submitted`, `confirmed`, `presented`) + per-thread heartbeats.
//! - Bounded zero-allocation dump that NEVER waits on a stalled producer lock.
//! - Configurable threshold (default 2 s), incident deduplication, and recovery reporting.
//! - Never claims an unconfirmed GPU execution stage without a confirmed marker.

use core::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering, fence};

pub const DEFAULT_FREEZE_LIMIT_NS: u64 = 2_000_000_000;
const LOAD_PATIENCE_MULTIPLIER: u64 = 15;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FreezeStep {
    Load = 0,
    FrameStart = 1,
    FenceWait = 2,
    FenceConfirmed = 3,
    CpuWork = 4,
    AcquireImage = 5,
    Record = 6,
    Recorded = 7,
    Submit = 8,
    Submitted = 9,
    Present = 10,
    Presented = 11,
    IoWait = 12,
    PipelineCompile = 13,
    TelemetryLost = 14,
}

impl FreezeStep {
    pub const fn from_u8(raw: u8) -> Option<Self> {
        match raw {
            0 => Some(Self::Load),
            1 => Some(Self::FrameStart),
            2 => Some(Self::FenceWait),
            3 => Some(Self::FenceConfirmed),
            4 => Some(Self::CpuWork),
            5 => Some(Self::AcquireImage),
            6 => Some(Self::Record),
            7 => Some(Self::Recorded),
            8 => Some(Self::Submit),
            9 => Some(Self::Submitted),
            10 => Some(Self::Present),
            11 => Some(Self::Presented),
            12 => Some(Self::IoWait),
            13 => Some(Self::PipelineCompile),
            14 => Some(Self::TelemetryLost),
            _ => None,
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Load => "load",
            Self::FrameStart => "frame_start",
            Self::FenceWait => "fence_wait",
            Self::FenceConfirmed => "fence_confirmed",
            Self::CpuWork => "cpu_work",
            Self::AcquireImage => "acquire_image",
            Self::Record => "record",
            Self::Recorded => "recorded",
            Self::Submit => "submit",
            Self::Submitted => "submitted",
            Self::Present => "present",
            Self::Presented => "presented",
            Self::IoWait => "io_wait",
            Self::PipelineCompile => "pipeline_compile",
            Self::TelemetryLost => "telemetry_lost",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FrameMilestones {
    pub started: u32,
    pub recorded: u32,
    pub submitted: u32,
    pub confirmed: u32,
    pub presented: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FreezeEvent {
    pub timestamp_ns: u64,
    pub frame: u32,
    pub slot: u8,
    pub step: FreezeStep,
    pub value: u64,
}

impl FreezeEvent {
    pub const EMPTY: Self = Self {
        timestamp_ns: 0,
        frame: 0,
        slot: 0,
        step: FreezeStep::FrameStart,
        value: 0,
    };
}

struct AtomicSlot {
    seq: AtomicU32, // 0 while writing; sequence + 1 when published
    timestamp_ns: AtomicU64,
    packed: AtomicU64, // frame << 32 | slot << 8 | step
    value: AtomicU64,
}

impl AtomicSlot {
    const fn new() -> Self {
        Self {
            seq: AtomicU32::new(0),
            timestamp_ns: AtomicU64::new(0),
            packed: AtomicU64::new(0),
            value: AtomicU64::new(0),
        }
    }
}

/// Lock-free journal capturing recent frame milestones, thread heartbeats, I/O and pipelines.
pub struct FreezeJournal<const ROOM: usize = 128, const MAX_THREADS: usize = 16> {
    slots: [AtomicSlot; ROOM],
    count: AtomicU32,
    started: AtomicU32,
    recorded: AtomicU32,
    submitted: AtomicU32,
    confirmed: AtomicU32,
    presented: AtomicU32,
    pipelines_compiled: AtomicU32,
    io_inflight: AtomicU32,
    telemetry_disconnected: AtomicBool,
    heartbeats_ns: [AtomicU64; MAX_THREADS],
}

impl<const ROOM: usize, const MAX_THREADS: usize> FreezeJournal<ROOM, MAX_THREADS> {
    pub const fn new() -> Self {
        Self {
            slots: [const { AtomicSlot::new() }; ROOM],
            count: AtomicU32::new(0),
            started: AtomicU32::new(0),
            recorded: AtomicU32::new(0),
            submitted: AtomicU32::new(0),
            confirmed: AtomicU32::new(0),
            presented: AtomicU32::new(0),
            pipelines_compiled: AtomicU32::new(0),
            io_inflight: AtomicU32::new(0),
            telemetry_disconnected: AtomicBool::new(false),
            heartbeats_ns: [const { AtomicU64::new(0) }; MAX_THREADS],
        }
    }

    /// Record a milestone from the frame producer without locking or allocating.
    pub fn note(&self, timestamp_ns: u64, frame: u32, slot: u8, step: FreezeStep, value: u64) {
        let count = self.count.load(Ordering::Relaxed);
        let cell = &self.slots[(count as usize) % ROOM];
        cell.seq.store(0, Ordering::Relaxed);
        fence(Ordering::Release);
        cell.timestamp_ns.store(timestamp_ns, Ordering::Relaxed);
        let packed = (u64::from(frame) << 32) | (u64::from(slot) << 8) | u64::from(step as u8);
        cell.packed.store(packed, Ordering::Relaxed);
        cell.value.store(value, Ordering::Relaxed);
        cell.seq.store(count.wrapping_add(1), Ordering::Release);

        match step {
            FreezeStep::FrameStart => self.started.store(frame, Ordering::Relaxed),
            FreezeStep::Recorded => self.recorded.store(frame, Ordering::Relaxed),
            FreezeStep::Submitted => self.submitted.store(frame, Ordering::Relaxed),
            FreezeStep::FenceConfirmed => self.confirmed.store(frame, Ordering::Relaxed),
            FreezeStep::Presented => self.presented.store(frame, Ordering::Relaxed),
            FreezeStep::PipelineCompile => {
                self.pipelines_compiled.fetch_add(1, Ordering::Relaxed);
            }
            FreezeStep::TelemetryLost => {
                self.telemetry_disconnected.store(true, Ordering::Release);
            }
            FreezeStep::Load => {
                self.started.store(0, Ordering::Relaxed);
                self.recorded.store(0, Ordering::Relaxed);
                self.submitted.store(0, Ordering::Relaxed);
                self.confirmed.store(0, Ordering::Relaxed);
                self.presented.store(0, Ordering::Relaxed);
            }
            _ => {}
        }
        self.count.store(count.wrapping_add(1), Ordering::Release);
    }

    #[inline]
    pub fn heartbeat(&self, thread_idx: usize, now_ns: u64) {
        if let Some(hb) = self.heartbeats_ns.get(thread_idx) {
            hb.store(now_ns, Ordering::Release);
        }
    }

    #[inline]
    pub fn set_io_inflight(&self, count: u32) {
        self.io_inflight.store(count, Ordering::Relaxed);
    }

    #[inline]
    pub fn mark_telemetry_disconnected(&self, disconnected: bool) {
        self.telemetry_disconnected
            .store(disconnected, Ordering::Release);
    }

    #[inline]
    pub fn count(&self) -> u32 {
        self.count.load(Ordering::Acquire)
    }

    #[inline]
    pub fn milestones(&self) -> FrameMilestones {
        FrameMilestones {
            started: self.started.load(Ordering::Relaxed),
            recorded: self.recorded.load(Ordering::Relaxed),
            submitted: self.submitted.load(Ordering::Relaxed),
            confirmed: self.confirmed.load(Ordering::Relaxed),
            presented: self.presented.load(Ordering::Relaxed),
        }
    }

    #[inline]
    pub fn pipelines_compiled(&self) -> u32 {
        self.pipelines_compiled.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn io_inflight(&self) -> u32 {
        self.io_inflight.load(Ordering::Relaxed)
    }

    #[inline]
    pub fn telemetry_disconnected(&self) -> bool {
        self.telemetry_disconnected.load(Ordering::Acquire)
    }

    pub fn heartbeat_ns(&self, thread_idx: usize) -> Option<u64> {
        let v = self.heartbeats_ns.get(thread_idx)?.load(Ordering::Acquire);
        (v != 0).then_some(v)
    }

    /// Lock-free bounded read of up to `out.len()` most recent consistent events (oldest first).
    /// Never blocks even if a producer thread is stalled.
    pub fn read_recent(&self, out: &mut [FreezeEvent]) -> usize {
        let count = self.count();
        let want = out.len().min(ROOM).min(count as usize) as u32;
        let mut written = 0usize;
        for back in (0..want).rev() {
            let number = count.wrapping_sub(back + 1);
            let cell = &self.slots[(number as usize) % ROOM];
            let mark = number.wrapping_add(1);
            if cell.seq.load(Ordering::Acquire) != mark {
                continue;
            }
            let timestamp_ns = cell.timestamp_ns.load(Ordering::Relaxed);
            let packed = cell.packed.load(Ordering::Relaxed);
            let value = cell.value.load(Ordering::Relaxed);
            fence(Ordering::Acquire);
            if cell.seq.load(Ordering::Relaxed) != mark {
                continue;
            }
            let Some(step) = FreezeStep::from_u8((packed & 0xff) as u8) else {
                continue;
            };
            out[written] = FreezeEvent {
                timestamp_ns,
                frame: (packed >> 32) as u32,
                slot: ((packed >> 8) & 0xff) as u8,
                step,
                value,
            };
            written += 1;
        }
        written
    }
}

impl<const ROOM: usize, const MAX_THREADS: usize> Default for FreezeJournal<ROOM, MAX_THREADS> {
    fn default() -> Self {
        Self::new()
    }
}

/// Conservative freeze cause classification backed strictly by confirmed markers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FreezeCategory {
    CpuStall,
    GpuFenceWait,
    DisplayAcquireWait,
    DisplayPresentWait,
    IoOrPipelineWait,
    TelemetryLoss,
    BetweenFrames,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FreezeVerdict {
    /// Emitted once per stall (deduplicated until next event arrives).
    Stopped {
        at: FreezeEvent,
        milestones: FrameMilestones,
        silence_ns: u64,
        category: FreezeCategory,
    },
    /// Emitted once when progress resumes after a reported stop.
    Recovered { duration_ns: u64 },
}

/// Stateful deduplicating freeze judge (configurable threshold, default 2 s).
pub struct FreezeJudge {
    pub limit_ns: u64,
    active_stop: Option<(u32, u64)>,
}

impl FreezeJudge {
    pub const fn new(limit_ns: u64) -> Self {
        Self {
            limit_ns,
            active_stop: None,
        }
    }

    pub fn classify(step: FreezeStep, telemetry_disconnected: bool) -> FreezeCategory {
        if telemetry_disconnected || step == FreezeStep::TelemetryLost {
            return FreezeCategory::TelemetryLoss;
        }
        match step {
            FreezeStep::FenceWait => FreezeCategory::GpuFenceWait,
            FreezeStep::AcquireImage => FreezeCategory::DisplayAcquireWait,
            FreezeStep::Present => FreezeCategory::DisplayPresentWait,
            FreezeStep::Load | FreezeStep::IoWait | FreezeStep::PipelineCompile => {
                FreezeCategory::IoOrPipelineWait
            }
            FreezeStep::CpuWork
            | FreezeStep::Record
            | FreezeStep::FrameStart
            | FreezeStep::FenceConfirmed => FreezeCategory::CpuStall,
            FreezeStep::Recorded
            | FreezeStep::Submit
            | FreezeStep::Submitted
            | FreezeStep::Presented => FreezeCategory::BetweenFrames,
            FreezeStep::TelemetryLost => FreezeCategory::TelemetryLoss,
        }
    }

    pub fn poll<const ROOM: usize, const MAX_THREADS: usize>(
        &mut self,
        journal: &FreezeJournal<ROOM, MAX_THREADS>,
        now_ns: u64,
    ) -> Option<FreezeVerdict> {
        let count = journal.count();
        let mut latest = [FreezeEvent::EMPTY; 1];
        if journal.read_recent(&mut latest) == 0 {
            return None;
        }
        let last = latest[0];

        if let Some((stopped_count, began_ns)) = self.active_stop {
            if count == stopped_count {
                return None; // Deduplicated: already reported this stall!
            }
            self.active_stop = None;
            return Some(FreezeVerdict::Recovered {
                duration_ns: last.timestamp_ns.saturating_sub(began_ns),
            });
        }

        let effective_limit = match last.step {
            FreezeStep::Load => self.limit_ns.saturating_mul(LOAD_PATIENCE_MULTIPLIER),
            _ => self.limit_ns,
        };
        let silence_ns = now_ns.saturating_sub(last.timestamp_ns);
        if silence_ns < effective_limit || journal.count() != count {
            return None;
        }

        self.active_stop = Some((count, last.timestamp_ns));
        Some(FreezeVerdict::Stopped {
            at: last,
            milestones: journal.milestones(),
            silence_ns,
            category: Self::classify(last.step, journal.telemetry_disconnected()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deduplicates_stops_and_distinguishes_cpu_fence_present_and_telemetry_loss() {
        let cases = [
            (FreezeStep::CpuWork, false, FreezeCategory::CpuStall),
            (FreezeStep::FenceWait, false, FreezeCategory::GpuFenceWait),
            (
                FreezeStep::Present,
                false,
                FreezeCategory::DisplayPresentWait,
            ),
            (FreezeStep::FenceWait, true, FreezeCategory::TelemetryLoss),
        ];

        for (step, disc, expected_cat) in cases {
            let journal: FreezeJournal<16, 4> = FreezeJournal::new();
            journal.note(100_000_000, 5, 0, FreezeStep::FrameStart, 0);
            journal.note(105_000_000, 5, 0, FreezeStep::Recorded, 0);
            journal.note(106_000_000, 5, 0, FreezeStep::Submitted, 0);
            journal.note(110_000_000, 5, 0, step, 0);
            journal.mark_telemetry_disconnected(disc);

            let mut judge = FreezeJudge::new(DEFAULT_FREEZE_LIMIT_NS);
            assert_eq!(judge.poll(&journal, 2_000_000_000), None);
            let first = judge.poll(&journal, 2_200_000_000).unwrap();
            match first {
                FreezeVerdict::Stopped {
                    category,
                    milestones,
                    ..
                } => {
                    assert_eq!(category, expected_cat);
                    assert_eq!(milestones.submitted, 5);
                }
                _ => panic!("expected Stopped"),
            }
            // Subsequent poll at 3s must be deduplicated!
            assert_eq!(judge.poll(&journal, 3_000_000_000), None);

            // Recovery once next event arrives.
            journal.note(3_500_000_000, 6, 1, FreezeStep::FrameStart, 0);
            assert_eq!(
                judge.poll(&journal, 3_600_000_000),
                Some(FreezeVerdict::Recovered {
                    duration_ns: 3_500_000_000 - 110_000_000
                })
            );
        }
    }
}
