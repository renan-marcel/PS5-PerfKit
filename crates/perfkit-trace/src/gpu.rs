// SPDX-License-Identifier: MIT OR Apache-2.0
//! `#![no_std]` GPU Profiler state machine (`07-GPU`).
//!
//! Guarantees:
//! - Validates `timestamp_valid_bits` and `timestamp_period_ns`; marks unsupported as `None`.
//! - Supports `SLOTS` frames in flight with per-slot query reuse and read-only-after-fence.
//! - Never calls `wait_idle` per frame.
//! - Tracks submits, draws, dispatches, barriers, and pipeline/descriptor binds.
//! - Caches pass names without heap allocation and invalidates automatically on dynamic pass change.
//! - Computes total GPU time from merged union of pass spans (never sums overlapping passes).

use core::cmp::Ordering;

/// Maximum pass slots per frame (matches `ps5-vulkan::Timestamps::MOST - 1 = 31` + headroom).
pub const MAX_GPU_PASSES: usize = 32;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GpuError {
    TimestampsUnsupported,
    FenceNotSignaled,
    InvalidSlot,
    InvalidTimestampCount,
    PassLimitExceeded,
}

/// Hardware timestamp query properties derived from `VkPhysicalDeviceLimits` & queue family.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GpuTimestampProps {
    pub timestamp_valid_bits: u32,
    pub timestamp_period_ns: f32,
}

impl GpuTimestampProps {
    #[inline]
    pub fn is_supported(self) -> bool {
        (1..=64).contains(&self.timestamp_valid_bits)
            && self.timestamp_period_ns.is_finite()
            && self.timestamp_period_ns > 0.0
    }

    #[inline]
    pub const fn mask(self) -> u64 {
        if self.timestamp_valid_bits >= 64 {
            u64::MAX
        } else if self.timestamp_valid_bits == 0 {
            0
        } else {
            (1u64 << self.timestamp_valid_bits) - 1
        }
    }

    /// Wrap-aware delta in nanoseconds for a pair of GPU timestamps, or `None` if unsupported.
    #[inline]
    pub fn delta_ns(self, start_raw: u64, end_raw: u64) -> Option<u64> {
        if !self.is_supported() {
            return None;
        }
        let mask = self.mask();
        let delta_ticks = end_raw.wrapping_sub(start_raw) & mask;
        let ns = (delta_ticks as f64) * f64::from(self.timestamp_period_ns);
        if !ns.is_finite() || ns < 0.0 || ns > (u64::MAX as f64) {
            None
        } else {
            Some(ns as u64)
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuCommandCounters {
    pub submits: u32,
    pub draws: u32,
    pub dispatches: u32,
    pub barriers: u32,
    pub binds: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuPassMeta {
    pub name_id: u16,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GpuPassTiming {
    pub meta: GpuPassMeta,
    /// Relative start from frame GPU origin in ns.
    pub start_ns: u64,
    /// Relative end from frame GPU origin in ns.
    pub end_ns: u64,
    pub duration_ns: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GpuFrameResult<const MAX_PASSES: usize = MAX_GPU_PASSES> {
    pub frame: u32,
    pub slot: usize,
    pub counters: GpuCommandCounters,
    /// Total non-overlapping GPU busy time across all measured passes in ns (`None` if unavailable).
    pub total_gpu_ns: Option<u64>,
    pub pass_count: usize,
    pub passes: [GpuPassTiming; MAX_PASSES],
}

#[derive(Clone, Copy, Debug)]
struct SlotState<const MAX_PASSES: usize> {
    in_flight: bool,
    frame: u32,
    counters: GpuCommandCounters,
    pass_count: usize,
    pass_meta: [GpuPassMeta; MAX_PASSES],
}

impl<const MAX_PASSES: usize> SlotState<MAX_PASSES> {
    const EMPTY: Self = Self {
        in_flight: false,
        frame: 0,
        counters: GpuCommandCounters {
            submits: 0,
            draws: 0,
            dispatches: 0,
            barriers: 0,
            binds: 0,
        },
        pass_count: 0,
        pass_meta: [GpuPassMeta {
            name_id: 0,
            width: 0,
            height: 0,
        }; MAX_PASSES],
    };
}

/// Zero-allocation GPU profiler tracking `SLOTS` frames in flight and caching pass tables.
pub struct GpuProfiler<const SLOTS: usize, const MAX_PASSES: usize = MAX_GPU_PASSES> {
    enabled: bool,
    props: GpuTimestampProps,
    slots: [SlotState<MAX_PASSES>; SLOTS],
    cached_passes: [GpuPassMeta; MAX_PASSES],
    cached_pass_count: usize,
    cache_hits: u64,
    cache_invalidations: u64,
}

impl<const SLOTS: usize, const MAX_PASSES: usize> GpuProfiler<SLOTS, MAX_PASSES> {
    pub const fn new(props: GpuTimestampProps, enabled: bool) -> Self {
        Self {
            enabled,
            props,
            slots: [SlotState::EMPTY; SLOTS],
            cached_passes: [GpuPassMeta {
                name_id: 0,
                width: 0,
                height: 0,
            }; MAX_PASSES],
            cached_pass_count: 0,
            cache_hits: 0,
            cache_invalidations: 0,
        }
    }

    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn timestamps_supported(&self) -> bool {
        self.props.is_supported()
    }

    pub const fn cache_hits(&self) -> u64 {
        self.cache_hits
    }

    pub const fn cache_invalidations(&self) -> u64 {
        self.cache_invalidations
    }

    /// Begin recording commands for `slot` (must already have passed its fence).
    pub fn begin_frame(&mut self, slot: usize, frame: u32) -> Result<(), GpuError> {
        let Some(st) = self.slots.get_mut(slot) else {
            return Err(GpuError::InvalidSlot);
        };
        if !self.enabled {
            st.in_flight = false;
            return Ok(());
        }
        st.in_flight = true;
        st.frame = frame;
        st.counters = GpuCommandCounters::default();
        st.pass_count = 0;
        Ok(())
    }

    #[inline]
    pub fn record_draw(&mut self, slot: usize) {
        if self.enabled {
            if let Some(st) = self.slots.get_mut(slot) {
                st.counters.draws = st.counters.draws.saturating_add(1);
            }
        }
    }

    #[inline]
    pub fn record_dispatch(&mut self, slot: usize) {
        if self.enabled {
            if let Some(st) = self.slots.get_mut(slot) {
                st.counters.dispatches = st.counters.dispatches.saturating_add(1);
            }
        }
    }

    #[inline]
    pub fn record_barrier(&mut self, slot: usize) {
        if self.enabled {
            if let Some(st) = self.slots.get_mut(slot) {
                st.counters.barriers = st.counters.barriers.saturating_add(1);
            }
        }
    }

    #[inline]
    pub fn record_bind(&mut self, slot: usize) {
        if self.enabled {
            if let Some(st) = self.slots.get_mut(slot) {
                st.counters.binds = st.counters.binds.saturating_add(1);
            }
        }
    }

    #[inline]
    pub fn record_submit(&mut self, slot: usize) {
        if self.enabled {
            if let Some(st) = self.slots.get_mut(slot) {
                st.counters.submits = st.counters.submits.saturating_add(1);
            }
        }
    }

    /// Register a pass for the frame being recorded in `slot`.
    pub fn push_pass(&mut self, slot: usize, meta: GpuPassMeta) -> Result<(), GpuError> {
        if !self.enabled {
            return Ok(());
        }
        let Some(st) = self.slots.get_mut(slot) else {
            return Err(GpuError::InvalidSlot);
        };
        if st.pass_count >= MAX_PASSES {
            return Err(GpuError::PassLimitExceeded);
        }
        st.pass_meta[st.pass_count] = meta;
        st.pass_count += 1;
        Ok(())
    }

    /// Update pass-name cache only when measured; invalidate automatically if passes changed.
    fn sync_pass_cache(&mut self, slot: usize) {
        let count = self.slots[slot].pass_count;
        let same = count == self.cached_pass_count
            && self.slots[slot].pass_meta[..count] == self.cached_passes[..count];
        if same {
            self.cache_hits = self.cache_hits.saturating_add(1);
        } else {
            self.cached_passes[..count].copy_from_slice(&self.slots[slot].pass_meta[..count]);
            self.cached_pass_count = count;
            self.cache_invalidations = self.cache_invalidations.saturating_add(1);
        }
    }

    /// Resolve a slot's GPU pass timings **strictly after its fence has signaled**.
    ///
    /// `pass_timestamp_pairs` holds `(start_raw_tick, end_raw_tick)` for each pass in the slot
    /// (allowing overlapping compute/graphics passes without double-counting total GPU time).
    pub fn resolve_after_fence(
        &mut self,
        slot: usize,
        fence_signaled: bool,
        pass_timestamp_pairs: Option<&[(u64, u64)]>,
    ) -> Result<Option<GpuFrameResult<MAX_PASSES>>, GpuError> {
        if slot >= SLOTS {
            return Err(GpuError::InvalidSlot);
        }
        if !self.enabled || !self.slots[slot].in_flight {
            return Ok(None);
        }
        if !fence_signaled {
            return Err(GpuError::FenceNotSignaled);
        }

        self.sync_pass_cache(slot);
        let st = self.slots[slot];
        self.slots[slot].in_flight = false;

        let mut passes = [GpuPassTiming::default(); MAX_PASSES];
        let mut total_gpu_ns = None;

        if self.props.is_supported() {
            if let Some(pairs) = pass_timestamp_pairs {
                if pairs.len() != st.pass_count {
                    return Err(GpuError::InvalidTimestampCount);
                }
                if !pairs.is_empty() {
                    let origin_raw = pairs[0].0;
                    let mut spans = [(0u64, 0u64); MAX_PASSES];
                    let mut valid_spans = 0usize;

                    for i in 0..st.pass_count {
                        let (raw_s, raw_e) = pairs[i];
                        let Some(dur) = self.props.delta_ns(raw_s, raw_e) else {
                            return Ok(Some(GpuFrameResult {
                                frame: st.frame,
                                slot,
                                counters: st.counters,
                                total_gpu_ns: None,
                                pass_count: st.pass_count,
                                passes,
                            }));
                        };
                        let rel_s = self.props.delta_ns(origin_raw, raw_s).unwrap_or(0);
                        let rel_e = rel_s.saturating_add(dur);
                        passes[i] = GpuPassTiming {
                            meta: st.pass_meta[i],
                            start_ns: rel_s,
                            end_ns: rel_e,
                            duration_ns: dur,
                        };
                        spans[valid_spans] = (rel_s, rel_e);
                        valid_spans += 1;
                    }

                    // Compute non-overlapping union of pass intervals so overlapping passes
                    // are NEVER summed as total GPU time.
                    total_gpu_ns = Some(union_spans_no_std(&mut spans[..valid_spans]));
                }
            }
        }

        Ok(Some(GpuFrameResult {
            frame: st.frame,
            slot,
            counters: st.counters,
            total_gpu_ns,
            pass_count: st.pass_count,
            passes,
        }))
    }
}

/// In-place insertion sort + interval union for `no_std` (at most 32 passes).
fn union_spans_no_std(spans: &mut [(u64, u64)]) -> u64 {
    if spans.is_empty() {
        return 0;
    }
    for i in 1..spans.len() {
        let key = spans[i];
        let mut j = i;
        while j > 0 && spans[j - 1].cmp(&key) == Ordering::Greater {
            spans[j] = spans[j - 1];
            j -= 1;
        }
        spans[j] = key;
    }
    let mut total = 0u64;
    let mut cur_s = spans[0].0;
    let mut cur_e = spans[0].1;
    for &(s, e) in &spans[1..] {
        if s <= cur_e {
            if e > cur_e {
                cur_e = e;
            }
        } else {
            total = total.saturating_add(cur_e.saturating_sub(cur_s));
            cur_s = s;
            cur_e = e;
        }
    }
    total.saturating_add(cur_e.saturating_sub(cur_s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_two_frames_in_flight_fence_guard_wrap_and_overlapping_passes() {
        // 32-bit GPU timestamp counter with 10 ns period.
        let props = GpuTimestampProps {
            timestamp_valid_bits: 32,
            timestamp_period_ns: 10.0,
        };
        let mut prof: GpuProfiler<2, 8> = GpuProfiler::new(props, true);
        assert!(prof.timestamps_supported());

        // Frame 1 on slot 0 (wraparound across 2^32 + overlapping passes!).
        prof.begin_frame(0, 1).unwrap();
        prof.push_pass(
            0,
            GpuPassMeta {
                name_id: 1,
                width: 1920,
                height: 1080,
            },
        )
        .unwrap();
        prof.push_pass(
            0,
            GpuPassMeta {
                name_id: 2,
                width: 1920,
                height: 1080,
            },
        )
        .unwrap();
        prof.record_draw(0);
        prof.record_barrier(0);
        prof.record_submit(0);

        // Frame 2 on slot 1 while slot 0 is still in flight!
        prof.begin_frame(1, 2).unwrap();
        prof.push_pass(
            1,
            GpuPassMeta {
                name_id: 1,
                width: 1920,
                height: 1080,
            },
        )
        .unwrap();
        prof.push_pass(
            1,
            GpuPassMeta {
                name_id: 2,
                width: 1920,
                height: 1080,
            },
        )
        .unwrap();
        prof.record_dispatch(1);
        prof.record_bind(1);
        prof.record_submit(1);

        // Reading slot 0 before its fence signals MUST fail cleanly.
        assert_eq!(
            prof.resolve_after_fence(0, false, Some(&[(0, 10), (10, 20)])),
            Err(GpuError::FenceNotSignaled)
        );

        // Resolve slot 0 after fence: pass 0 = [0xFFFF_FFF0 -> +100 ticks = 1000ns],
        // pass 1 overlaps [start + 40 ticks -> +80 ticks = 800ns] -> union = 1200ns, NOT 1800ns!
        let r0 = prof
            .resolve_after_fence(
                0,
                true,
                Some(&[
                    (0xFFFF_FFF0, 0x0000_0054), // delta = 100 ticks -> 1000 ns
                    (0x0000_0018, 0x0000_0068), // starts at +40 ticks (400ns), dur 80 ticks (800ns) -> ends 1200ns
                ]),
            )
            .unwrap()
            .unwrap();
        assert_eq!(r0.frame, 1);
        assert_eq!(r0.counters.draws, 1);
        assert_eq!(r0.counters.barriers, 1);
        assert_eq!(r0.passes[0].duration_ns, 1000);
        assert_eq!(r0.passes[1].duration_ns, 800);
        assert_eq!(r0.total_gpu_ns, Some(1200));
        assert_eq!(prof.cache_invalidations(), 1);
        assert_eq!(prof.cache_hits(), 0);

        // Slot 1 has identical passes -> cache hit!
        let r1 = prof
            .resolve_after_fence(1, true, Some(&[(1000, 1050), (1050, 1100)]))
            .unwrap()
            .unwrap();
        assert_eq!(r1.total_gpu_ns, Some(1000));
        assert_eq!(prof.cache_hits(), 1);

        // Dynamic pass change invalidates cache automatically.
        prof.begin_frame(0, 3).unwrap();
        prof.push_pass(
            0,
            GpuPassMeta {
                name_id: 9,
                width: 3840,
                height: 2160,
            },
        )
        .unwrap();
        let _ = prof.resolve_after_fence(0, true, Some(&[(0, 50)])).unwrap();
        assert_eq!(prof.cache_invalidations(), 2);
    }

    #[test]
    fn handles_unsupported_timestamps_and_off_mode() {
        let no_ts = GpuTimestampProps {
            timestamp_valid_bits: 0,
            timestamp_period_ns: 0.0,
        };
        let mut prof: GpuProfiler<2, 4> = GpuProfiler::new(no_ts, true);
        assert!(!prof.timestamps_supported());
        prof.begin_frame(0, 1).unwrap();
        prof.push_pass(
            0,
            GpuPassMeta {
                name_id: 1,
                width: 640,
                height: 480,
            },
        )
        .unwrap();
        let res = prof
            .resolve_after_fence(0, true, Some(&[(0, 100)]))
            .unwrap()
            .unwrap();
        assert_eq!(res.total_gpu_ns, None); // unavailable, never 0!

        // Off mode produces None and does not touch cache.
        prof.set_enabled(false);
        prof.begin_frame(0, 2).unwrap();
        assert_eq!(prof.resolve_after_fence(0, true, None).unwrap(), None);
    }
}
