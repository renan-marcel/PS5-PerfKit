// SPDX-License-Identifier: MIT OR Apache-2.0
//! Independent `#![no_std]` core for PS5-PerfKit.
//!
//! Separates stable ABI/contract types (`abi`) from zero-allocation hot-path
//! counters and fixed-capacity ring buffers (`collector`).

#![no_std]

#[cfg(feature = "alloc")]
extern crate alloc;

pub mod abi;
pub mod collector;

pub use abi::{
    ABI_VERSION, CounterKind, CounterSlot, InstrumentationMode, MetricSample,
    PLATFORM_CAP_DIRECT_MEMORY_TOTAL, PLATFORM_CAP_FLEXIBLE_MEMORY, PLATFORM_CAP_GPU_TIMESTAMPS,
    PLATFORM_CAP_HIGH_RES_CLOCK, PlatformCapabilities, RuntimeTarget, ScopeEvent, StatusCode,
};
pub use collector::{LightCollector, ScopeGuard};

/// Compile-time ceiling of instrumentation enabled in this build.
pub const COMPILE_TIME_MODE: InstrumentationMode = {
    #[cfg(feature = "mode-full")]
    {
        InstrumentationMode::Full
    }
    #[cfg(all(not(feature = "mode-full"), feature = "mode-light"))]
    {
        InstrumentationMode::Light
    }
    #[cfg(all(not(feature = "mode-full"), not(feature = "mode-light")))]
    {
        InstrumentationMode::Off
    }
};

/// Returns `true` when instrumentation is compiled out completely (`mode-off`).
#[inline(always)]
pub const fn is_compiled_out() -> bool {
    matches!(COMPILE_TIME_MODE, InstrumentationMode::Off)
}

/// Zero-cost scope macro: when compiled with `--no-default-features --features mode-off`,
/// neither the collector nor the arguments are evaluated.
#[macro_export]
macro_rules! perf_record_scope {
    ($collector:expr, $scope_id:expr, $start_ns:expr, $end_ns:expr, $thread_id:expr) => {{
        #[cfg(any(feature = "mode-light", feature = "mode-full"))]
        {
            ($collector).record_scope($scope_id, $start_ns, $end_ns, $thread_id);
        }
        #[cfg(not(any(feature = "mode-light", feature = "mode-full")))]
        {}
    }};
}

/// Zero-cost counter increment macro: arguments are not evaluated in `mode-off`.
#[macro_export]
macro_rules! perf_record_counter {
    ($collector:expr, $counter_id:expr, $delta:expr) => {{
        #[cfg(any(feature = "mode-light", feature = "mode-full"))]
        {
            ($collector).add_counter($counter_id, $delta);
        }
        #[cfg(not(any(feature = "mode-light", feature = "mode-full")))]
        {}
    }};
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::sync::atomic::{AtomicU32, Ordering};

    #[test]
    fn compile_time_mode_and_abi_version_are_valid() {
        assert_eq!(ABI_VERSION, 1);
        assert_eq!(core::mem::size_of::<ScopeEvent>(), 32);
        assert_eq!(core::mem::align_of::<ScopeEvent>(), 8);
        assert_eq!(core::mem::size_of::<MetricSample>(), 32);
        assert_eq!(core::mem::align_of::<MetricSample>(), 8);
        assert_eq!(core::mem::size_of::<CounterSlot>(), 24);
        assert_eq!(core::mem::align_of::<CounterSlot>(), 8);
        assert_eq!(core::mem::size_of::<PlatformCapabilities>(), 16);
    }

    #[test]
    fn light_collector_records_without_allocations_and_counts_drops() {
        let collector: LightCollector<4, 4> = LightCollector::new(InstrumentationMode::Light);
        assert_eq!(collector.mode(), InstrumentationMode::Light);
        assert_eq!(collector.dropped_events(), 0);

        for _i in 0..6u32 {
            perf_record_scope!(
                &collector,
                _i,
                u64::from(_i) * 100,
                u64::from(_i) * 100 + 50,
                1
            );
        }
        perf_record_counter!(&collector, 0, 7);
        perf_record_counter!(&collector, 0, 5);
        perf_record_counter!(&collector, 99, 1); // out-of-range safely ignored

        #[cfg(any(feature = "mode-light", feature = "mode-full"))]
        {
            assert_eq!(collector.recorded_events(), 4);
            assert_eq!(collector.dropped_events(), 2);
            assert_eq!(collector.counter_value(0), Some(12));
            assert_eq!(collector.counter_value(99), None);
            let mut out = [ScopeEvent::EMPTY; 4];
            let n = collector.drain_scopes(&mut out);
            assert_eq!(n, 4);
            assert_eq!(out[0].scope_id, 0);
            assert_eq!(out[3].scope_id, 3);
            assert_eq!(out[0].duration_ns(), Some(50));
        }
    }

    #[test]
    fn runtime_off_mode_is_noop() {
        let collector: LightCollector<4, 4> = LightCollector::new(InstrumentationMode::Off);
        collector.record_scope(1, 10, 20, 1);
        collector.add_counter(0, 42);
        assert_eq!(collector.recorded_events(), 0);
        assert_eq!(collector.dropped_events(), 0);
        assert_eq!(collector.counter_value(0), Some(0));
    }

    #[test]
    fn scope_event_handles_clock_inversion_as_unavailable() {
        let ev = ScopeEvent {
            scope_id: 7,
            thread_id: 2,
            start_ns: 500,
            end_ns: 400,
            flags: 0,
            _reserved: 0,
        };
        assert_eq!(ev.duration_ns(), None);
    }

    #[cfg(all(
        feature = "mode-off",
        not(feature = "mode-light"),
        not(feature = "mode-full")
    ))]
    #[test]
    fn mode_off_never_evaluates_macro_arguments() {
        let _collector: LightCollector<4, 4> = LightCollector::new(InstrumentationMode::Full);
        let side_effects = AtomicU32::new(0);
        let _bump = || -> u64 {
            side_effects.fetch_add(1, Ordering::Relaxed);
            123
        };
        perf_record_scope!(&_collector, 1, _bump(), _bump(), 1);
        perf_record_counter!(&_collector, 0, _bump());
        assert_eq!(side_effects.load(Ordering::Relaxed), 0);
        assert!(is_compiled_out());
    }

    #[cfg(any(feature = "mode-light", feature = "mode-full"))]
    #[test]
    fn side_effect_sanity_when_enabled() {
        let collector: LightCollector<4, 4> = LightCollector::new(InstrumentationMode::Light);
        let side_effects = AtomicU32::new(0);
        let bump = || -> u64 {
            side_effects.fetch_add(1, Ordering::Relaxed);
            10
        };
        perf_record_counter!(&collector, 1, bump());
        assert_eq!(side_effects.load(Ordering::Relaxed), 1);
        assert!(!is_compiled_out());
    }
}
