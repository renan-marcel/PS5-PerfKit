// SPDX-License-Identifier: MIT OR Apache-2.0
//! Statistical analysis engine for PS5-PerfKit.
//!
//! Houses the canonical implementations of Frame Pacing analysis (`pacing`) and
//! A/B regression comparison (added in `11-AB`). Performance Studio (.NET 10)
//! consumes these outputs without duplicating estimators.

pub mod pacing;
