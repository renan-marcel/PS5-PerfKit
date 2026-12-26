// SPDX-License-Identifier: GPL-3.0-or-later
//! Isolated `#![no_std]` adapter boundary for `PS5_PayloadSDK`.
//!
//! Preserves the distinction between a PS5 **Title** (full direct memory total +
//! optional RADV/Vulkan) and a PS5 **Payload** (no direct memory total, limited
//! pool, no RADV) without copying any SDK code into permissive crates.

#![no_std]

use perfkit_core::{
    PLATFORM_CAP_DIRECT_MEMORY_TOTAL, PLATFORM_CAP_FLEXIBLE_MEMORY, PLATFORM_CAP_GPU_TIMESTAMPS,
    PLATFORM_CAP_HIGH_RES_CLOCK, PlatformCapabilities, RuntimeTarget,
};

/// Execution profile observed on the console.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ps5ExecutionProfile {
    /// ELF payload launched by elfldr/PS5Launcher (`direct_total == None`, no RADV).
    Payload,
    /// Native title (`PPSAxxxxx`, `direct_total == Some(...)`, optional RADV).
    Title { has_gpu_timestamps: bool },
}

/// Normalized memory snapshot distinguishing absent direct total (Payload) from zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ps5MemorySnapshot {
    pub direct_total_bytes: Option<u64>,
    pub direct_free_bytes: Option<u64>,
    pub direct_largest_bytes: Option<u64>,
    pub flexible_configured_bytes: Option<u64>,
    pub flexible_available_bytes: Option<u64>,
}

/// Build capability descriptor strictly respecting Title vs Payload limits.
pub const fn capabilities_for(
    profile: Ps5ExecutionProfile,
    max_counters: u32,
) -> PlatformCapabilities {
    match profile {
        Ps5ExecutionProfile::Payload => PlatformCapabilities::new(
            RuntimeTarget::Ps5Payload,
            PLATFORM_CAP_HIGH_RES_CLOCK | PLATFORM_CAP_FLEXIBLE_MEMORY,
            max_counters,
        ),
        Ps5ExecutionProfile::Title { has_gpu_timestamps } => {
            let mut flags = PLATFORM_CAP_HIGH_RES_CLOCK
                | PLATFORM_CAP_DIRECT_MEMORY_TOTAL
                | PLATFORM_CAP_FLEXIBLE_MEMORY;
            if has_gpu_timestamps {
                flags |= PLATFORM_CAP_GPU_TIMESTAMPS;
            }
            PlatformCapabilities::new(RuntimeTarget::Ps5Title, flags, max_counters)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_and_title_capabilities_never_conflate() {
        let payload = capabilities_for(Ps5ExecutionProfile::Payload, 32);
        assert_eq!(payload.target, RuntimeTarget::Ps5Payload as u32);
        assert!(!payload.has_flag(PLATFORM_CAP_DIRECT_MEMORY_TOTAL));
        assert!(!payload.has_flag(PLATFORM_CAP_GPU_TIMESTAMPS));
        assert!(payload.has_flag(PLATFORM_CAP_FLEXIBLE_MEMORY));

        let title = capabilities_for(
            Ps5ExecutionProfile::Title {
                has_gpu_timestamps: true,
            },
            32,
        );
        assert_eq!(title.target, RuntimeTarget::Ps5Title as u32);
        assert!(title.has_flag(PLATFORM_CAP_DIRECT_MEMORY_TOTAL));
        assert!(title.has_flag(PLATFORM_CAP_GPU_TIMESTAMPS));
    }
}
