// SPDX-License-Identifier: MIT OR Apache-2.0
//! Minimal GPU-free host adapter for validating PS5-PerfKit on PC.

use perfkit_core::{
    InstrumentationMode, LightCollector, PLATFORM_CAP_HIGH_RES_CLOCK, PlatformCapabilities,
    RuntimeTarget, ScopeEvent, ScopeGuard,
};
use std::sync::OnceLock;
use std::time::Instant;

/// Monotonic host clock in nanoseconds since first call.
pub fn host_now_ns() -> u64 {
    static ORIGIN: OnceLock<Instant> = OnceLock::new();
    ORIGIN.get_or_init(Instant::now).elapsed().as_nanos() as u64
}

/// Capabilities exposed by the minimal GPU-free host adapter.
pub const fn capabilities(max_counters: u32) -> PlatformCapabilities {
    PlatformCapabilities::new(
        RuntimeTarget::HostPc,
        PLATFORM_CAP_HIGH_RES_CLOCK,
        max_counters,
    )
}

/// Minimal GPU-free consumer exercising OFF/LIGHT/FULL modes without heap allocations
/// in the recording loop.
pub struct HostConsumer<const MAX_EVENTS: usize = 64, const MAX_COUNTERS: usize = 16> {
    collector: LightCollector<MAX_EVENTS, MAX_COUNTERS>,
}

impl<const MAX_EVENTS: usize, const MAX_COUNTERS: usize> HostConsumer<MAX_EVENTS, MAX_COUNTERS> {
    pub const fn new(mode: InstrumentationMode) -> Self {
        Self {
            collector: LightCollector::new(mode),
        }
    }

    pub fn set_mode(&self, mode: InstrumentationMode) {
        self.collector.set_mode(mode);
    }

    pub fn run_frame(&self, frame_idx: u64) -> u64 {
        let _guard = ScopeGuard::enter(&self.collector, host_now_ns, 1, 0);
        // Deterministic minimal CPU work without GPU.
        let mut acc = frame_idx.wrapping_mul(6364136223846793005);
        for i in 0..64u64 {
            acc = acc.wrapping_add(i.rotate_left(7));
        }
        self.collector.add_counter(0, 1);
        acc
    }

    pub fn drain(&self, out: &mut [ScopeEvent]) -> usize {
        self.collector.drain_scopes(out)
    }

    pub fn frame_count(&self) -> Option<u64> {
        self.collector.counter_value(0)
    }

    pub fn dropped(&self) -> u64 {
        self.collector.dropped_events()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpu_free_host_consumer_runs_all_modes() {
        let caps = capabilities(16);
        assert_eq!(caps.target, RuntimeTarget::HostPc as u32);
        assert!(caps.has_flag(PLATFORM_CAP_HIGH_RES_CLOCK));
        assert!(!caps.has_flag(perfkit_core::PLATFORM_CAP_GPU_TIMESTAMPS));

        let consumer: HostConsumer<16, 4> = HostConsumer::new(InstrumentationMode::Off);
        let _ = consumer.run_frame(1);
        assert_eq!(consumer.frame_count(), Some(0));

        consumer.set_mode(InstrumentationMode::Light);
        for f in 0..4u64 {
            let _ = consumer.run_frame(f);
        }
        assert_eq!(consumer.frame_count(), Some(4));
        let mut buf = [ScopeEvent::EMPTY; 8];
        let n = consumer.drain(&mut buf);
        assert_eq!(n, 4);
        assert!(buf[..n].iter().all(|e| e.duration_ns().is_some()));
        assert_eq!(consumer.dropped(), 0);
    }
}
