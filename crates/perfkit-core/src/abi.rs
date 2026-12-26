// SPDX-License-Identifier: MIT OR Apache-2.0
//! Stable C-compatible ABI types with compile-time size, alignment, and offset assertions.

use core::mem::{align_of, offset_of, size_of};

/// Current binary interface version shared across Rust, C, and C++ consumers.
pub const ABI_VERSION: u32 = 1;

/// Sentinel for unavailable unsigned 64-bit measurements across C ABI boundaries.
/// Unavailable values are NEVER represented as zero.
pub const UNAVAILABLE_U64: u64 = u64::MAX;

/// Instrumentation collection mode.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InstrumentationMode {
    /// Disabled: zero work in hot path (and compiled out when `mode-off` is active).
    Off = 0,
    /// Low-overhead essential counters and pre-allocated bounded buffers.
    Light = 1,
    /// Detailed timeline, per-thread events, and subsystem capture.
    Full = 2,
}

impl InstrumentationMode {
    #[inline]
    pub const fn from_u32(raw: u32) -> Option<Self> {
        match raw {
            0 => Some(Self::Off),
            1 => Some(Self::Light),
            2 => Some(Self::Full),
            _ => None,
        }
    }
}

/// Target execution class (never conflates PS5 Title with PS5 Payload or PC Host).
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RuntimeTarget {
    Unknown = 0,
    HostPc = 1,
    Ps5Payload = 2,
    Ps5Title = 3,
}

impl RuntimeTarget {
    #[inline]
    pub const fn from_u32(raw: u32) -> Option<Self> {
        match raw {
            0 => Some(Self::Unknown),
            1 => Some(Self::HostPc),
            2 => Some(Self::Ps5Payload),
            3 => Some(Self::Ps5Title),
            _ => None,
        }
    }
}

/// Status codes returned across the C ABI.
#[repr(i32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusCode {
    Ok = 0,
    InvalidArgument = -1,
    Unsupported = -2,
    BufferFull = -3,
    Disabled = -4,
    AbiMismatch = -5,
}

/// Counter semantic category.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CounterKind {
    MonotonicCount = 0,
    GaugeBytes = 1,
    DurationNs = 2,
}

/// Capability bitflags for [`PlatformCapabilities`].
pub const PLATFORM_CAP_HIGH_RES_CLOCK: u32 = 1 << 0;
pub const PLATFORM_CAP_DIRECT_MEMORY_TOTAL: u32 = 1 << 1;
pub const PLATFORM_CAP_FLEXIBLE_MEMORY: u32 = 1 << 2;
pub const PLATFORM_CAP_GPU_TIMESTAMPS: u32 = 1 << 3;

/// Platform capability summary, explicitly separating Title vs Payload capabilities.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlatformCapabilities {
    pub abi_version: u32,
    pub target: u32,
    pub flags: u32,
    pub max_counters: u32,
}

impl PlatformCapabilities {
    pub const fn new(target: RuntimeTarget, flags: u32, max_counters: u32) -> Self {
        Self {
            abi_version: ABI_VERSION,
            target: target as u32,
            flags,
            max_counters,
        }
    }

    #[inline]
    pub const fn has_flag(self, flag: u32) -> bool {
        (self.flags & flag) == flag
    }
}

/// Fixed-size scope event in nanoseconds (32 bytes, 8-byte aligned).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScopeEvent {
    pub scope_id: u32,
    pub thread_id: u32,
    pub start_ns: u64,
    pub end_ns: u64,
    pub flags: u32,
    pub _reserved: u32,
}

impl ScopeEvent {
    pub const EMPTY: Self = Self {
        scope_id: 0,
        thread_id: 0,
        start_ns: 0,
        end_ns: 0,
        flags: 0,
        _reserved: 0,
    };

    /// Duration in nanoseconds, or `None` if timestamps are inverted or unavailable.
    #[inline]
    pub const fn duration_ns(self) -> Option<u64> {
        if self.start_ns == UNAVAILABLE_U64 || self.end_ns == UNAVAILABLE_U64 {
            return None;
        }
        self.end_ns.checked_sub(self.start_ns)
    }
}

/// Fixed-size counter slot (24 bytes, 8-byte aligned).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CounterSlot {
    pub counter_id: u32,
    pub kind: u32,
    pub value: u64,
    pub samples: u64,
}

/// Fixed-size generic metric sample with explicit availability flag (32 bytes, 8-byte aligned).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MetricSample {
    pub metric_id: u32,
    pub available: u32,
    pub value: u64,
    pub timestamp_ns: u64,
    pub frame_index: u64,
}

impl MetricSample {
    pub const fn available(
        metric_id: u32,
        value: u64,
        timestamp_ns: u64,
        frame_index: u64,
    ) -> Self {
        Self {
            metric_id,
            available: 1,
            value,
            timestamp_ns,
            frame_index,
        }
    }

    pub const fn unavailable(metric_id: u32, timestamp_ns: u64, frame_index: u64) -> Self {
        Self {
            metric_id,
            available: 0,
            value: UNAVAILABLE_U64,
            timestamp_ns,
            frame_index,
        }
    }

    #[inline]
    pub const fn get(self) -> Option<u64> {
        if self.available == 1 {
            Some(self.value)
        } else {
            None
        }
    }
}

// Compile-time ABI layout verification.
const _: () = {
    assert!(size_of::<PlatformCapabilities>() == 16);
    assert!(align_of::<PlatformCapabilities>() == 4);
    assert!(offset_of!(PlatformCapabilities, abi_version) == 0);
    assert!(offset_of!(PlatformCapabilities, target) == 4);
    assert!(offset_of!(PlatformCapabilities, flags) == 8);
    assert!(offset_of!(PlatformCapabilities, max_counters) == 12);

    assert!(size_of::<ScopeEvent>() == 32);
    assert!(align_of::<ScopeEvent>() == 8);
    assert!(offset_of!(ScopeEvent, scope_id) == 0);
    assert!(offset_of!(ScopeEvent, thread_id) == 4);
    assert!(offset_of!(ScopeEvent, start_ns) == 8);
    assert!(offset_of!(ScopeEvent, end_ns) == 16);
    assert!(offset_of!(ScopeEvent, flags) == 24);

    assert!(size_of::<CounterSlot>() == 24);
    assert!(align_of::<CounterSlot>() == 8);
    assert!(offset_of!(CounterSlot, counter_id) == 0);
    assert!(offset_of!(CounterSlot, kind) == 4);
    assert!(offset_of!(CounterSlot, value) == 8);
    assert!(offset_of!(CounterSlot, samples) == 16);

    assert!(size_of::<MetricSample>() == 32);
    assert!(align_of::<MetricSample>() == 8);
    assert!(offset_of!(MetricSample, metric_id) == 0);
    assert!(offset_of!(MetricSample, available) == 4);
    assert!(offset_of!(MetricSample, value) == 8);
    assert!(offset_of!(MetricSample, timestamp_ns) == 16);
    assert!(offset_of!(MetricSample, frame_index) == 24);
};
