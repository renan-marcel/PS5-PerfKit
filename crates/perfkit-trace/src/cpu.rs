// SPDX-License-Identifier: MIT OR Apache-2.0
//! Zero-allocation RAII CPU work & wait scopes for `#![no_std]` Rust (`06-CPU`).

use crate::{ProducerRing, RecordKind};
use perfkit_clock::HighResClock;

/// RAII CPU work scope. Records `ScopeBegin` on enter and `ScopeEnd` on drop
/// (including early return), tagging `task_id` for cross-thread migration tracking.
pub struct CpuScope<'a, C: HighResClock, const CAP: usize, const SUM: usize> {
    ring: &'a ProducerRing<CAP, SUM>,
    clock: &'a C,
    name_id: u16,
    frame: u32,
    slot: u8,
    task_id: u32,
    start_ticks: u64,
}

impl<'a, C: HighResClock, const CAP: usize, const SUM: usize> CpuScope<'a, C, CAP, SUM> {
    #[inline]
    pub fn enter(
        ring: &'a ProducerRing<CAP, SUM>,
        clock: &'a C,
        name_id: u16,
        frame: u32,
        slot: u8,
        task_id: u32,
    ) -> Self {
        let start_ticks = clock.now_ticks();
        let _ = ring.push(
            RecordKind::ScopeBegin,
            name_id,
            frame,
            slot,
            task_id,
            start_ticks,
            0,
        );
        Self {
            ring,
            clock,
            name_id,
            frame,
            slot,
            task_id,
            start_ticks,
        }
    }
}

impl<C: HighResClock, const CAP: usize, const SUM: usize> Drop for CpuScope<'_, C, CAP, SUM> {
    #[inline]
    fn drop(&mut self) {
        let end_ticks = self.clock.now_ticks();
        let dur = end_ticks.saturating_sub(self.start_ticks);
        let _ = self.ring.push(
            RecordKind::ScopeEnd,
            self.name_id,
            self.frame,
            self.slot,
            self.task_id,
            end_ticks,
            dur,
        );
    }
}

/// RAII wait scope (distinguishes idle waiting from active CPU work).
pub struct WaitScope<'a, C: HighResClock, const CAP: usize, const SUM: usize> {
    ring: &'a ProducerRing<CAP, SUM>,
    clock: &'a C,
    name_id: u16,
    frame: u32,
    slot: u8,
    task_id: u32,
    start_ticks: u64,
}

impl<'a, C: HighResClock, const CAP: usize, const SUM: usize> WaitScope<'a, C, CAP, SUM> {
    #[inline]
    pub fn enter(
        ring: &'a ProducerRing<CAP, SUM>,
        clock: &'a C,
        name_id: u16,
        frame: u32,
        slot: u8,
        task_id: u32,
    ) -> Self {
        let start_ticks = clock.now_ticks();
        let _ = ring.push(
            RecordKind::WaitBegin,
            name_id,
            frame,
            slot,
            task_id,
            start_ticks,
            0,
        );
        Self {
            ring,
            clock,
            name_id,
            frame,
            slot,
            task_id,
            start_ticks,
        }
    }
}

impl<C: HighResClock, const CAP: usize, const SUM: usize> Drop for WaitScope<'_, C, CAP, SUM> {
    #[inline]
    fn drop(&mut self) {
        let end_ticks = self.clock.now_ticks();
        let dur = end_ticks.saturating_sub(self.start_ticks);
        let _ = self.ring.push(
            RecordKind::WaitEnd,
            self.name_id,
            self.frame,
            self.slot,
            self.task_id,
            end_ticks,
            dur,
        );
    }
}
