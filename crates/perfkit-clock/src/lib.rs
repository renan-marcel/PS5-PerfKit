// SPDX-License-Identifier: MIT OR Apache-2.0
//! High-resolution clock abstraction with replaceable platform backends.
//!
//! Designed in response to R34 (`PS5_Vulkan/docs/HARDWARE_FINDINGS.md`):
//! `clock_gettime` pays ~20.3 us/call on PS5 while `sceKernelReadTsc` /
//! `sceKernelGetProcessTimeCounter` cost ~12 ns/call. However, lower read
//! latency alone NEVER authorizes automatic selection: fast counters require
//! explicit hardware validation of frequency, monotonicity across cores/threads,
//! and ordering semantics before promotion over the conservative fallback.

#![cfg_attr(not(feature = "std"), no_std)]

use core::sync::atomic::{AtomicU64, Ordering};

/// Origin of timestamps in a session or measurement series.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClockSource {
    HostMonotonicInstant,
    Simulated,
    Ps5ClockGettimeMonotonic,
    Ps5ProcessTimeCounter,
    Ps5ReadTsc,
    GpuTimestamp,
    Unknown,
}

impl ClockSource {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::HostMonotonicInstant => "host_monotonic_instant",
            Self::Simulated => "simulated",
            Self::Ps5ClockGettimeMonotonic => "ps5_clock_gettime_monotonic",
            Self::Ps5ProcessTimeCounter => "ps5_process_time_counter",
            Self::Ps5ReadTsc => "ps5_read_tsc",
            Self::GpuTimestamp => "gpu_timestamp",
            Self::Unknown => "unknown",
        }
    }
}

/// Time domain of a timestamp stream. Domains must never be subtracted across
/// incompatible origins without explicit correlation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClockDomain {
    MonotonicNs,
    RawTscTicks,
    ProcessCounterTicks,
    GpuTicks,
    SimulatedNs,
}

impl ClockDomain {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::MonotonicNs => "monotonic_ns",
            Self::RawTscTicks => "raw_tsc_ticks",
            Self::ProcessCounterTicks => "process_counter_ticks",
            Self::GpuTicks => "gpu_ticks",
            Self::SimulatedNs => "simulated_ns",
        }
    }
}

/// Validation status of a clock backend.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClockReliability {
    /// Semantically verified monotonic across threads on target hardware.
    VerifiedMonotonic,
    /// Candidate fast counter requiring on-console monotonicity/frequency validation.
    RequiresHardwareValidation,
    /// Conservative OS fallback (`clock_gettime(CLOCK_MONOTONIC)`).
    ConservativeFallback,
}

/// Metadata describing a clock backend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClockInfo {
    pub source: ClockSource,
    pub domain: ClockDomain,
    pub frequency_hz: Option<u64>,
    pub valid_bits: u32,
    pub reliability: ClockReliability,
    pub cross_core_monotonic_verified: bool,
    pub title_compatible: bool,
    pub payload_compatible: bool,
}

/// Overflow-safe fixed-point converter from raw ticks to nanoseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TickConverter {
    frequency_hz: u64,
    valid_bits: u32,
}

impl TickConverter {
    /// Construct a converter. Returns `None` if `frequency_hz == 0` or `valid_bits`
    /// is outside `1..=64`.
    pub const fn new(frequency_hz: u64, valid_bits: u32) -> Option<Self> {
        if frequency_hz == 0 || valid_bits == 0 || valid_bits > 64 {
            return None;
        }
        Some(Self {
            frequency_hz,
            valid_bits,
        })
    }

    pub const fn frequency_hz(self) -> u64 {
        self.frequency_hz
    }

    pub const fn valid_bits(self) -> u32 {
        self.valid_bits
    }

    #[inline]
    pub const fn mask(self) -> u64 {
        if self.valid_bits == 64 {
            u64::MAX
        } else {
            (1u64 << self.valid_bits) - 1
        }
    }

    /// Compute unsigned wrap-aware tick delta within `valid_bits`.
    /// Returns `None` if `end` appears to have gone slightly backwards beyond a
    /// strict monotonic expectation when `allow_wrap == false`.
    #[inline]
    pub const fn delta_ticks(self, start: u64, end: u64, allow_wrap: bool) -> Option<u64> {
        let mask = self.mask();
        let s = start & mask;
        let e = end & mask;
        if e >= s {
            Some(e - s)
        } else if allow_wrap {
            Some(e.wrapping_sub(s) & mask)
        } else {
            None
        }
    }

    /// Convert a tick delta into nanoseconds using exact `u128` arithmetic
    /// (`floor(delta * 1e9 / freq)`), avoiding intermediate `u64` overflow.
    #[inline]
    pub const fn ticks_to_ns(self, delta_ticks: u64) -> Option<u64> {
        let scaled = (delta_ticks as u128).checked_mul(1_000_000_000u128);
        let Some(num) = scaled else {
            return None;
        };
        let ns = num / (self.frequency_hz as u128);
        if ns > (u64::MAX as u128) {
            None
        } else {
            Some(ns as u64)
        }
    }

    /// Compute elapsed nanoseconds between `start` and `end`.
    #[inline]
    pub const fn elapsed_ns(self, start: u64, end: u64, allow_wrap: bool) -> Option<u64> {
        let Some(delta) = self.delta_ticks(start, end, allow_wrap) else {
            return None;
        };
        self.ticks_to_ns(delta)
    }
}

/// Replaceable clock backend trait.
pub trait HighResClock {
    fn info(&self) -> ClockInfo;
    fn now_ticks(&self) -> u64;

    /// Convert an interval in this clock's domain to nanoseconds.
    fn elapsed_ns(&self, start_ticks: u64, end_ticks: u64) -> Option<u64> {
        let info = self.info();
        let freq = info.frequency_hz?;
        let conv = TickConverter::new(freq, info.valid_bits)?;
        conv.elapsed_ns(start_ticks, end_ticks, info.valid_bits < 64)
    }
}

/// Result of calibrating a raw counter against a reference monotonic clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CalibrationResult {
    pub estimated_frequency_hz: u64,
    pub reference_elapsed_ns: u64,
    pub raw_elapsed_ticks: u64,
    pub converter: TickConverter,
}

/// Calibrate a raw tick counter against a reference nanosecond clock.
/// Returns `None` if either delta is zero, inverted, or overflows.
pub fn calibrate_counter(
    ref_start_ns: u64,
    ref_end_ns: u64,
    raw_start_ticks: u64,
    raw_end_ticks: u64,
    valid_bits: u32,
) -> Option<CalibrationResult> {
    let ref_elapsed = ref_end_ns.checked_sub(ref_start_ns)?;
    if ref_elapsed == 0 {
        return None;
    }
    let mask = if valid_bits == 64 {
        u64::MAX
    } else if valid_bits > 0 && valid_bits < 64 {
        (1u64 << valid_bits) - 1
    } else {
        return None;
    };
    let raw_delta = raw_end_ticks.wrapping_sub(raw_start_ticks) & mask;
    if raw_delta == 0 {
        return None;
    }
    let freq_u128 = ((raw_delta as u128) * 1_000_000_000u128) / (ref_elapsed as u128);
    let freq = u64::try_from(freq_u128).ok()?;
    let converter = TickConverter::new(freq, valid_bits)?;
    Some(CalibrationResult {
        estimated_frequency_hz: freq,
        reference_elapsed_ns: ref_elapsed,
        raw_elapsed_ticks: raw_delta,
        converter,
    })
}

/// Deterministic simulated clock for unit tests and replay.
pub struct SimulatedClock {
    ticks: AtomicU64,
    frequency_hz: u64,
    valid_bits: u32,
    domain: ClockDomain,
}

impl SimulatedClock {
    pub const fn new_ns(initial_ns: u64) -> Self {
        Self {
            ticks: AtomicU64::new(initial_ns),
            frequency_hz: 1_000_000_000,
            valid_bits: 64,
            domain: ClockDomain::SimulatedNs,
        }
    }

    pub const fn with_frequency(
        initial_ticks: u64,
        frequency_hz: u64,
        valid_bits: u32,
        domain: ClockDomain,
    ) -> Self {
        Self {
            ticks: AtomicU64::new(initial_ticks),
            frequency_hz,
            valid_bits,
            domain,
        }
    }

    pub fn advance(&self, delta_ticks: u64) -> u64 {
        self.ticks.fetch_add(delta_ticks, Ordering::SeqCst) + delta_ticks
    }

    pub fn set(&self, ticks: u64) {
        self.ticks.store(ticks, Ordering::SeqCst);
    }
}

impl HighResClock for SimulatedClock {
    fn info(&self) -> ClockInfo {
        ClockInfo {
            source: ClockSource::Simulated,
            domain: self.domain,
            frequency_hz: Some(self.frequency_hz),
            valid_bits: self.valid_bits,
            reliability: ClockReliability::VerifiedMonotonic,
            cross_core_monotonic_verified: true,
            title_compatible: true,
            payload_compatible: true,
        }
    }

    fn now_ticks(&self) -> u64 {
        self.ticks.load(Ordering::SeqCst)
    }
}

/// Hardware validation evidence required before promoting a fast PS5 counter
/// (`sceKernelGetProcessTimeCounter` or `sceKernelReadTsc`) over `clock_gettime`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ps5ClockCandidate {
    pub source: ClockSource,
    pub frequency_hz: Option<u64>,
    pub valid_bits: u32,
    pub hardware_validated: bool,
    pub cross_core_monotonic_verified: bool,
    pub thread_migration_verified: bool,
    pub payload_compatible: bool,
    pub title_compatible: bool,
}

/// Conservative PS5 clock selection policy.
///
/// Never picks a faster counter purely on latency; requires explicit hardware
/// validation of frequency, cross-core monotonicity, thread migration, and
/// execution profile compatibility (Title vs Payload).
pub fn select_ps5_clock(candidates: &[Ps5ClockCandidate], is_payload: bool) -> ClockInfo {
    for c in candidates {
        let profile_ok = if is_payload {
            c.payload_compatible
        } else {
            c.title_compatible
        };
        if profile_ok
            && c.hardware_validated
            && c.cross_core_monotonic_verified
            && c.thread_migration_verified
            && c.frequency_hz.is_some_and(|f| f > 0)
            && (1..=64).contains(&c.valid_bits)
        {
            let domain = match c.source {
                ClockSource::Ps5ReadTsc => ClockDomain::RawTscTicks,
                ClockSource::Ps5ProcessTimeCounter => ClockDomain::ProcessCounterTicks,
                _ => ClockDomain::MonotonicNs,
            };
            return ClockInfo {
                source: c.source,
                domain,
                frequency_hz: c.frequency_hz,
                valid_bits: c.valid_bits,
                reliability: ClockReliability::VerifiedMonotonic,
                cross_core_monotonic_verified: true,
                title_compatible: c.title_compatible,
                payload_compatible: c.payload_compatible,
            };
        }
    }

    // Conservative fallback: POSIX CLOCK_MONOTONIC via clock_gettime.
    ClockInfo {
        source: ClockSource::Ps5ClockGettimeMonotonic,
        domain: ClockDomain::MonotonicNs,
        frequency_hz: Some(1_000_000_000),
        valid_bits: 64,
        reliability: ClockReliability::ConservativeFallback,
        cross_core_monotonic_verified: true,
        title_compatible: true,
        payload_compatible: true,
    }
}

/// Host monotonic clock backed by `std::time::Instant`.
#[cfg(feature = "std")]
pub struct HostMonotonicClock {
    origin: std::time::Instant,
}

#[cfg(feature = "std")]
impl HostMonotonicClock {
    pub fn new() -> Self {
        Self {
            origin: std::time::Instant::now(),
        }
    }
}

#[cfg(feature = "std")]
impl Default for HostMonotonicClock {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "std")]
impl HighResClock for HostMonotonicClock {
    fn info(&self) -> ClockInfo {
        ClockInfo {
            source: ClockSource::HostMonotonicInstant,
            domain: ClockDomain::MonotonicNs,
            frequency_hz: Some(1_000_000_000),
            valid_bits: 64,
            reliability: ClockReliability::VerifiedMonotonic,
            cross_core_monotonic_verified: true,
            title_compatible: false,
            payload_compatible: false,
        }
    }

    #[inline]
    fn now_ticks(&self) -> u64 {
        self.origin.elapsed().as_nanos() as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tick_converter_matches_r34_ps5_tsc_without_overflow() {
        // R34 reported PS5 TSC frequency: 1,596,300,232 Hz (32,167,462 ticks over 20.150 ms).
        let conv = TickConverter::new(1_596_300_232, 64).unwrap();
        let ns = conv.ticks_to_ns(32_167_462).unwrap();
        // Expect ~20,151,260 ns (within 2 us of 20.151 ms).
        assert!((20_150_000..=20_152_000).contains(&ns), "ns={ns}");

        // Large 100-year tick count must not overflow intermediate u128 multiplication.
        let ten_years_ticks = 1_596_300_232u64 * 315_360_000;
        let ten_years_ns = conv.ticks_to_ns(ten_years_ticks).unwrap();
        assert_eq!(ten_years_ns, 315_360_000_000_000_000);
    }

    #[test]
    fn tick_converter_handles_wraparound_and_inversion() {
        // 32-bit counter wrapping across 2^32.
        let conv32 = TickConverter::new(1_000_000_000, 32).unwrap();
        assert_eq!(
            conv32.elapsed_ns(0xFFFF_FF00, 0x0000_0100, true),
            Some(0x200)
        );
        assert_eq!(conv32.elapsed_ns(0xFFFF_FF00, 0x0000_0100, false), None);

        // Zero frequency rejected.
        assert!(TickConverter::new(0, 64).is_none());
        assert!(TickConverter::new(1000, 0).is_none());
        assert!(TickConverter::new(1000, 65).is_none());
    }

    #[test]
    fn calibration_recovers_tsc_frequency_and_rejects_bad_windows() {
        let cal = calibrate_counter(1_000_000, 21_150_000, 100, 32_167_562, 64).unwrap();
        // 32,167,462 ticks / 20.15 ms = ~1,596,400,099 Hz.
        assert!((1_596_000_000..=1_597_000_000).contains(&cal.estimated_frequency_hz));

        // Zero / inverted reference window rejected.
        assert!(calibrate_counter(500, 500, 0, 100, 64).is_none());
        assert!(calibrate_counter(600, 500, 0, 100, 64).is_none());
        assert!(calibrate_counter(0, 1000, 50, 50, 64).is_none());
    }

    #[test]
    fn ps5_selector_defaults_to_conservative_fallback_until_validated() {
        let unvalidated_fast = [Ps5ClockCandidate {
            source: ClockSource::Ps5ReadTsc,
            frequency_hz: Some(1_596_300_232),
            valid_bits: 64,
            hardware_validated: false,
            cross_core_monotonic_verified: false,
            thread_migration_verified: false,
            payload_compatible: true,
            title_compatible: true,
        }];
        let chosen = select_ps5_clock(&unvalidated_fast, false);
        assert_eq!(chosen.source, ClockSource::Ps5ClockGettimeMonotonic);
        assert_eq!(chosen.reliability, ClockReliability::ConservativeFallback);

        // Once explicitly hardware-validated for Title, it may be promoted;
        // if not payload_compatible, Payload still gets conservative fallback.
        let validated_title_only = [Ps5ClockCandidate {
            source: ClockSource::Ps5ProcessTimeCounter,
            frequency_hz: Some(1_596_300_232),
            valid_bits: 64,
            hardware_validated: true,
            cross_core_monotonic_verified: true,
            thread_migration_verified: true,
            payload_compatible: false,
            title_compatible: true,
        }];
        let title_choice = select_ps5_clock(&validated_title_only, false);
        assert_eq!(title_choice.source, ClockSource::Ps5ProcessTimeCounter);
        assert_eq!(
            title_choice.reliability,
            ClockReliability::VerifiedMonotonic
        );

        let payload_choice = select_ps5_clock(&validated_title_only, true);
        assert_eq!(payload_choice.source, ClockSource::Ps5ClockGettimeMonotonic);
        assert_eq!(
            payload_choice.reliability,
            ClockReliability::ConservativeFallback
        );
    }

    #[test]
    fn simulated_and_host_clocks_are_monotonic() {
        let sim = SimulatedClock::new_ns(1000);
        let t0 = sim.now_ticks();
        sim.advance(250);
        let t1 = sim.now_ticks();
        assert_eq!(sim.elapsed_ns(t0, t1), Some(250));

        #[cfg(feature = "std")]
        {
            let host = HostMonotonicClock::new();
            let a = host.now_ticks();
            std::thread::sleep(std::time::Duration::from_millis(2));
            let b = host.now_ticks();
            let elapsed = host.elapsed_ns(a, b).unwrap();
            assert!(elapsed >= 1_000_000);
        }
    }
}
