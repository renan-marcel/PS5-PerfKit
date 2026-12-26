// SPDX-License-Identifier: GPL-3.0-or-later
//! Isolated `#![no_std]` adapter boundary for `PS5_Vulkan` (`ps5-vulkan` crate).
//!
//! Bridges `VkPhysicalDeviceLimits::timestampPeriod`, queue `timestampValidBits`,
//! sequential `Timestamps::read_points` outputs (up to 32 points), and
//! `Device::memory()` into `perfkit-trace::gpu::GpuProfiler` without copying
//! GPL code into permissive crates.

#![no_std]

use perfkit_trace::gpu::{
    GpuFrameResult, GpuPassMeta, GpuProfiler, GpuTimestampProps, MAX_GPU_PASSES,
};

/// Snapshot mirroring `ps5_vulkan::Memory` (`bytes`, `peak`, `allocations`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VulkanMemorySnapshot {
    pub bytes: u64,
    pub peak: u64,
    pub allocations: u32,
}

/// Convert sequential `Timestamps` cumulative points (`[p0, p1, ..., pn]` where `p0`
/// is start-of-frame and `p1..=pn` are pass ends) into `(start, end)` timestamp pairs.
pub fn sequential_points_to_pairs<const MAX_PASSES: usize>(
    points: &[u64],
    out: &mut [(u64, u64); MAX_PASSES],
) -> usize {
    if points.len() < 2 {
        return 0;
    }
    let count = (points.len() - 1).min(MAX_PASSES);
    for i in 0..count {
        out[i] = (points[i], points[i + 1]);
    }
    count
}

/// Construct a [`GpuProfiler`] configured from `ps5-vulkan` queue/device properties.
pub const fn new_vulkan_gpu_profiler<const SLOTS: usize>(
    timestamp_valid_bits: u32,
    timestamp_period_ns: f32,
    enabled: bool,
) -> GpuProfiler<SLOTS, MAX_GPU_PASSES> {
    GpuProfiler::new(
        GpuTimestampProps {
            timestamp_valid_bits,
            timestamp_period_ns,
        },
        enabled,
    )
}

/// Convenience helper for resolving sequential `ps5-vulkan::Timestamps` points after fence.
pub fn resolve_sequential_frame<const SLOTS: usize>(
    profiler: &mut GpuProfiler<SLOTS, MAX_GPU_PASSES>,
    slot: usize,
    fence_signaled: bool,
    raw_points: Option<&[u64]>,
) -> Result<Option<GpuFrameResult<MAX_GPU_PASSES>>, perfkit_trace::gpu::GpuError> {
    let mut pairs = [(0u64, 0u64); MAX_GPU_PASSES];
    let slice = raw_points.map(|pts| {
        let n = sequential_points_to_pairs(pts, &mut pairs);
        &pairs[..n]
    });
    profiler.resolve_after_fence(slot, fence_signaled, slice)
}

/// Helper to build a [`GpuPassMeta`] from pass ID and 2D extent.
pub const fn pass_meta(name_id: u16, width: u32, height: u32) -> GpuPassMeta {
    GpuPassMeta {
        name_id,
        width,
        height,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_sequential_ps5_vulkan_points_and_resolves_after_fence() {
        let mut prof = new_vulkan_gpu_profiler::<2>(64, 1.0, true);
        prof.begin_frame(0, 1).unwrap();
        prof.push_pass(0, pass_meta(1, 3840, 2160)).unwrap();
        prof.push_pass(0, pass_meta(2, 3840, 2160)).unwrap();

        let res = resolve_sequential_frame(&mut prof, 0, true, Some(&[1_000, 3_500, 5_000]))
            .unwrap()
            .unwrap();
        assert_eq!(res.passes[0].duration_ns, 2_500);
        assert_eq!(res.passes[1].duration_ns, 1_500);
        assert_eq!(res.total_gpu_ns, Some(4_000));
    }
}
