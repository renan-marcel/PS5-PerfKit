// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reproducible host microbenchmark measuring:
//! 1. High-resolution clock read latency (`HostMonotonicClock`).
//! 2. Instrumentation overhead across `OFF`, `LIGHT`, and `FULL` modes on a
//!    fixed synthetic CPU reference workload (host-only; never extrapolated to PS5).

use perfkit_clock::{HighResClock, HostMonotonicClock};
use perfkit_core::{InstrumentationMode, LightCollector, ScopeEvent};
use std::hint::black_box;

fn percentile(sorted: &[u64], pct: usize) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = (sorted.len() * pct).div_ceil(100).saturating_sub(1);
    sorted[idx.min(sorted.len() - 1)]
}

fn reference_work(seed: u64, work_iters: u64) -> u64 {
    let mut acc = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    for i in 0..work_iters {
        acc = acc.wrapping_add(i.rotate_left(13) ^ 0xA5A5_5A5A);
        acc = acc.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    }
    black_box(acc)
}

fn main() {
    let clock = HostMonotonicClock::new();
    let info = clock.info();
    println!(
        "clock_source={} domain={} freq_hz={:?}",
        info.source.as_str(),
        info.domain.as_str(),
        info.frequency_hz
    );

    // 1. Clock read latency over 100,000 calls (batched in 1,000 windows of 100 reads).
    const WINDOWS: usize = 1000;
    const CALLS_PER_WINDOW: u64 = 100;
    let mut read_ns_per_call = Vec::with_capacity(WINDOWS);
    for _ in 0..100 {
        black_box(clock.now_ticks());
    }
    for _ in 0..WINDOWS {
        let t0 = clock.now_ticks();
        let mut sink = 0u64;
        for _ in 0..CALLS_PER_WINDOW {
            sink = sink.wrapping_add(clock.now_ticks());
        }
        black_box(sink);
        let t1 = clock.now_ticks();
        if let Some(el) = clock.elapsed_ns(t0, t1) {
            read_ns_per_call.push(el / CALLS_PER_WINDOW);
        }
    }
    read_ns_per_call.sort_unstable();
    println!(
        "clock_read_latency_ns: p50={} p95={} p99={} max={}",
        percentile(&read_ns_per_call, 50),
        percentile(&read_ns_per_call, 95),
        percentile(&read_ns_per_call, 99),
        read_ns_per_call.last().copied().unwrap_or(0)
    );

    // 2. Reference frame workload (~100 us/frame on host) measuring OFF vs LIGHT vs FULL.
    // Alternating order (OFF, LIGHT, FULL, FULL, LIGHT, OFF) over 5 rounds of 200 frames.
    const FRAMES: usize = 200;
    const WORK_ITERS: u64 = 40_000;
    const ROUNDS: usize = 5;

    let collector: LightCollector<1024, 16> = LightCollector::new(InstrumentationMode::Off);
    let mut drain_buf = [ScopeEvent::EMPTY; 1024];

    let mut run_series = |mode: InstrumentationMode, scopes_per_frame: u32| -> u64 {
        collector.set_mode(mode);
        let start = clock.now_ticks();
        let mut checksum = 0u64;
        for f in 0..FRAMES {
            if mode == InstrumentationMode::Off {
                checksum ^= reference_work(f as u64, WORK_ITERS);
            } else {
                let s0 = clock.now_ticks();
                checksum ^= reference_work(f as u64, WORK_ITERS);
                let s1 = clock.now_ticks();
                collector.record_scope(0, s0, s1, 0);
                collector.add_counter(0, 1);
                for sc in 1..scopes_per_frame {
                    let a = clock.now_ticks();
                    let b = clock.now_ticks();
                    collector.record_scope(sc, a, b, 0);
                }
            }
            if f % 64 == 63 {
                black_box(collector.drain_scopes(&mut drain_buf));
            }
        }
        black_box(collector.drain_scopes(&mut drain_buf));
        black_box(checksum);
        let end = clock.now_ticks();
        clock.elapsed_ns(start, end).unwrap_or(0)
    };

    // Warmup
    let _ = run_series(InstrumentationMode::Off, 1);
    let _ = run_series(InstrumentationMode::Light, 1);
    let _ = run_series(InstrumentationMode::Full, 8);

    let mut off_ns = Vec::with_capacity(ROUNDS * 2);
    let mut light_ns = Vec::with_capacity(ROUNDS * 2);
    let mut full_ns = Vec::with_capacity(ROUNDS * 2);

    for _ in 0..ROUNDS {
        off_ns.push(run_series(InstrumentationMode::Off, 1));
        light_ns.push(run_series(InstrumentationMode::Light, 1));
        full_ns.push(run_series(InstrumentationMode::Full, 8));

        full_ns.push(run_series(InstrumentationMode::Full, 8));
        light_ns.push(run_series(InstrumentationMode::Light, 1));
        off_ns.push(run_series(InstrumentationMode::Off, 1));
    }

    off_ns.sort_unstable();
    light_ns.sort_unstable();
    full_ns.sort_unstable();

    let off_p50 = percentile(&off_ns, 50) as f64;
    let light_p50 = percentile(&light_ns, 50) as f64;
    let full_p50 = percentile(&full_ns, 50) as f64;
    let light_overhead_pct = ((light_p50 - off_p50) / off_p50.max(1.0)) * 100.0;
    let full_overhead_pct = ((full_p50 - off_p50) / off_p50.max(1.0)) * 100.0;

    println!(
        "host_overhead_200f: off_p50_us={:.1} light_p50_us={:.1} ({:+.2}%) full_p50_us={:.1} ({:+.2}%) dropped={}",
        off_p50 / 1e3,
        light_p50 / 1e3,
        light_overhead_pct,
        full_p50 / 1e3,
        full_overhead_pct,
        collector.dropped_events()
    );
}
