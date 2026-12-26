// SPDX-License-Identifier: MIT OR Apache-2.0
//! Statistical analysis engine for PS5-PerfKit.
//!
//! Houses canonical implementations of CPU profiling (`cpu`), Frame Pacing (`pacing`),
//! and A/B regression comparison (`ab`).

pub mod ab;
pub mod cpu;
pub mod freeze;
pub mod memory;
pub mod pacing;
