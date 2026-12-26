// SPDX-License-Identifier: MIT OR Apache-2.0
//! Compares `Off`, `Summary`, and `Full` tracing modes on the same reference workload.

use perfkit_clock::{HighResClock, HostMonotonicClock};
use perfkit_trace::{ProducerRing, RecordKind, StaticNameTable, TraceMode, TraceRecord};
use std::hint::black_box;

fn workload(seed: u64) -> u64 {
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    for i in 0..25_000u64 {
        x = x
            .wrapping_add(i.rotate_left(9))
            .wrapping_mul(0xBF58_476D_1CE4_E5B9);
    }
    black_box(x)
}

fn main() {
    let clock = HostMonotonicClock::new();
    let mut names: StaticNameTable<16> = StaticNameTable::new();
    let id_frame = names.register("frame").unwrap();
    let ring: ProducerRing<1024, 16> = ProducerRing::new(0, TraceMode::Off);
    let mut drain_buf = [TraceRecord::EMPTY; 1024];

    for (label, mode) in [
        ("OFF", TraceMode::Off),
        ("SUMMARY", TraceMode::Summary),
        ("FULL", TraceMode::Full),
    ] {
        ring.set_mode(mode);
        let t0 = clock.now_ticks();
        let mut acc = 0u64;
        for f in 0..200u32 {
            let s0 = if mode == TraceMode::Off {
                0
            } else {
                clock.now_ticks()
            };
            acc ^= workload(u64::from(f));
            let s1 = if mode == TraceMode::Off {
                0
            } else {
                clock.now_ticks()
            };
            let _ = ring.push(
                RecordKind::ScopeEnd,
                id_frame,
                f,
                (f & 1) as u8,
                0,
                s1,
                s1.saturating_sub(s0),
            );
            if f % 64 == 63 {
                black_box(ring.drain(&mut drain_buf));
            }
        }
        black_box(ring.drain(&mut drain_buf));
        black_box(acc);
        let elapsed_us = clock.elapsed_ns(t0, clock.now_ticks()).unwrap_or(0) as f64 / 1e3;
        println!(
            "mode={label:7} elapsed_200f_us={elapsed_us:9.1} dropped={}",
            ring.dropped_total()
        );
    }
}
