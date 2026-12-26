// SPDX-License-Identifier: MIT OR Apache-2.0
//! CPU Profiler Analyzer (`06-CPU`).
//!
//! Computes inclusive time (recursion-safe), exclusive (self) time, call counts,
//! work vs wait vs non-overlapping wall time, observed critical path, and
//! cross-thread task migration by `task_id`. Incomplete scopes caused by dropped
//! events are excluded from sums and explicitly counted.

use perfkit_clock::TickConverter;
use perfkit_trace::{RecordKind, TraceRecord};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CpuHotspot {
    pub name_id: u16,
    pub name: String,
    pub calls: u64,
    pub inclusive_ns: u64,
    pub exclusive_ns: u64,
    pub max_single_ns: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskMigration {
    pub task_id: u32,
    pub from_producer: u16,
    pub to_producer: u16,
    pub timestamp_ns: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CpuProfileReport {
    pub total_work_ns: u64,
    pub total_wait_ns: u64,
    /// Union of active work intervals across all threads (never double-counts overlapping threads).
    pub wall_work_ns: u64,
    /// Longest sequential chain of completed scopes on any single thread/task.
    pub observed_critical_path_ns: u64,
    pub incomplete_scopes: u64,
    pub hotspots: Vec<CpuHotspot>,
    pub migrations: Vec<TaskMigration>,
}

#[derive(Clone, Debug)]
struct OpenFrame {
    name_id: u16,
    start_ticks: u64,
    child_ns: u64,
    is_wait: bool,
}

/// Merge overlapping `[start, end)` intervals and return total non-overlapping union length.
fn union_interval_ns(intervals: &mut [(u64, u64)]) -> u64 {
    if intervals.is_empty() {
        return 0;
    }
    intervals.sort_unstable_by_key(|&(s, e)| (s, e));
    let mut total = 0u64;
    let mut cur_s = intervals[0].0;
    let mut cur_e = intervals[0].1;
    for &(s, e) in &intervals[1..] {
        if s <= cur_e {
            cur_e = cur_e.max(e);
        } else {
            total = total.saturating_add(cur_e.saturating_sub(cur_s));
            cur_s = s;
            cur_e = e;
        }
    }
    total.saturating_add(cur_e.saturating_sub(cur_s))
}

/// Analyze a slice of [`TraceRecord`]s using `converter` and a static name lookup.
pub fn analyze_cpu_trace(
    records: &[TraceRecord],
    converter: TickConverter,
    name_lookup: impl Fn(u16) -> Option<String>,
) -> CpuProfileReport {
    // Group per producer preserving sequence order.
    let mut per_producer: BTreeMap<u16, Vec<&TraceRecord>> = BTreeMap::new();
    for rec in records {
        per_producer.entry(rec.producer_id).or_default().push(rec);
    }
    for list in per_producer.values_mut() {
        list.sort_by_key(|r| r.sequence);
    }

    // Track cross-thread task migration by non-zero `task_id` on scope start/resume events.
    let mut task_events: Vec<(u64, u32, u16)> = records
        .iter()
        .filter(|r| {
            r.task_id != 0
                && matches!(
                    RecordKind::from_u8(r.kind),
                    Some(RecordKind::ScopeBegin | RecordKind::WaitBegin)
                )
        })
        .filter_map(|r| {
            let ns = converter.ticks_to_ns(r.timestamp_ticks)?;
            Some((ns, r.task_id, r.producer_id))
        })
        .collect();
    task_events.sort_by_key(|&(ns, tid, _)| (ns, tid));
    let mut last_owner: BTreeMap<u32, u16> = BTreeMap::new();
    let mut migrations = Vec::new();
    for (ns, tid, prod) in task_events {
        if let Some(&prev) = last_owner.get(&tid) {
            if prev != prod {
                migrations.push(TaskMigration {
                    task_id: tid,
                    from_producer: prev,
                    to_producer: prod,
                    timestamp_ns: ns,
                });
            }
        }
        last_owner.insert(tid, prod);
    }

    let mut hotspots_map: BTreeMap<u16, CpuHotspot> = BTreeMap::new();
    let mut work_intervals: Vec<(u64, u64)> = Vec::new();
    let mut total_work_ns = 0u64;
    let mut total_wait_ns = 0u64;
    let mut incomplete_scopes = 0u64;
    let mut critical_path_ns = 0u64;

    for list in per_producer.values() {
        let mut stack: Vec<OpenFrame> = Vec::new();
        let mut producer_top_level_ns = 0u64;

        for rec in list {
            let Some(kind) = RecordKind::from_u8(rec.kind) else {
                continue;
            };
            match kind {
                RecordKind::ScopeBegin | RecordKind::WaitBegin => {
                    stack.push(OpenFrame {
                        name_id: rec.name_id,
                        start_ticks: rec.timestamp_ticks,
                        child_ns: 0,
                        is_wait: kind == RecordKind::WaitBegin,
                    });
                }
                RecordKind::ScopeEnd | RecordKind::WaitEnd => {
                    let is_wait = kind == RecordKind::WaitEnd;
                    // Match top frame with same name_id and kind; unwind mismatched unclosed frames as incomplete.
                    let match_pos = stack
                        .iter()
                        .rposition(|f| f.name_id == rec.name_id && f.is_wait == is_wait);
                    let Some(pos) = match_pos else {
                        incomplete_scopes += 1;
                        continue;
                    };
                    // Any frames opened inside `pos` that never got a matching end are incomplete.
                    let dropped_inner = stack.len() - 1 - pos;
                    incomplete_scopes += dropped_inner as u64;
                    stack.truncate(pos + 1);
                    let frame = stack.pop().unwrap();

                    let Some(dur_ns) =
                        converter.elapsed_ns(frame.start_ticks, rec.timestamp_ticks, false)
                    else {
                        incomplete_scopes += 1;
                        continue;
                    };
                    let self_ns = dur_ns.saturating_sub(frame.child_ns);

                    if let Some(parent) = stack.last_mut() {
                        parent.child_ns = parent.child_ns.saturating_add(dur_ns);
                    } else {
                        producer_top_level_ns = producer_top_level_ns.saturating_add(dur_ns);
                    }

                    if is_wait {
                        total_wait_ns = total_wait_ns.saturating_add(self_ns);
                    } else {
                        total_work_ns = total_work_ns.saturating_add(self_ns);
                        if let (Some(s_ns), Some(e_ns)) = (
                            converter.ticks_to_ns(frame.start_ticks),
                            converter.ticks_to_ns(rec.timestamp_ticks),
                        ) {
                            if e_ns >= s_ns {
                                work_intervals.push((s_ns, e_ns));
                            }
                        }
                        // Recursion guard: only add inclusive_ns if `name_id` is NOT already
                        // active higher on the same thread's call stack.
                        let active_names: BTreeSet<u16> = stack
                            .iter()
                            .filter(|f| !f.is_wait)
                            .map(|f| f.name_id)
                            .collect();
                        let entry =
                            hotspots_map
                                .entry(frame.name_id)
                                .or_insert_with(|| CpuHotspot {
                                    name_id: frame.name_id,
                                    name: name_lookup(frame.name_id)
                                        .unwrap_or_else(|| format!("scope_{}", frame.name_id)),
                                    calls: 0,
                                    inclusive_ns: 0,
                                    exclusive_ns: 0,
                                    max_single_ns: 0,
                                });
                        entry.calls += 1;
                        if !active_names.contains(&frame.name_id) {
                            entry.inclusive_ns = entry.inclusive_ns.saturating_add(dur_ns);
                        }
                        entry.exclusive_ns = entry.exclusive_ns.saturating_add(self_ns);
                        entry.max_single_ns = entry.max_single_ns.max(dur_ns);
                    }
                }
                _ => {}
            }
        }
        // Any remaining open scopes on the stack never closed -> exclude from sums!
        incomplete_scopes += stack.len() as u64;
        critical_path_ns = critical_path_ns.max(producer_top_level_ns);
    }

    let wall_work_ns = union_interval_ns(&mut work_intervals);
    let mut hotspots: Vec<CpuHotspot> = hotspots_map.into_values().collect();
    hotspots.sort_by(|a, b| {
        b.exclusive_ns
            .cmp(&a.exclusive_ns)
            .then(a.name_id.cmp(&b.name_id))
    });

    CpuProfileReport {
        total_work_ns,
        total_wait_ns,
        wall_work_ns,
        observed_critical_path_ns: critical_path_ns,
        incomplete_scopes,
        hotspots,
        migrations,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use perfkit_clock::{HighResClock, SimulatedClock};
    use perfkit_trace::cpu::{CpuScope, WaitScope};
    use perfkit_trace::{ProducerRing, StaticNameTable, TraceMode};

    fn recurse(depth: u32, ring: &ProducerRing<64, 16>, clock: &SimulatedClock, id_rec: u16) {
        let _g = CpuScope::enter(ring, clock, id_rec, 1, 0, 10);
        clock.advance(100);
        if depth > 0 {
            recurse(depth - 1, ring, clock, id_rec);
        }
    }

    fn early_return_fn(
        abort_early: bool,
        ring: &ProducerRing<64, 16>,
        clock: &SimulatedClock,
        id_early: u16,
    ) -> u32 {
        let _g = CpuScope::enter(ring, clock, id_early, 1, 0, 10);
        clock.advance(50);
        if abort_early {
            return 1;
        }
        clock.advance(500);
        2
    }

    #[test]
    fn nested_recursion_early_return_and_lost_event_exclusion() {
        let clock = SimulatedClock::new_ns(0);
        let mut names: StaticNameTable<16> = StaticNameTable::new();
        let id_root = names.register("root").unwrap();
        let id_rec = names.register("recurse").unwrap();
        let id_early = names.register("early").unwrap();
        let id_wait = names.register("gpu_fence_wait").unwrap();
        let id_lost = names.register("lost_scope").unwrap();

        let ring: ProducerRing<64, 16> = ProducerRing::new(0, TraceMode::Full);
        {
            let _root = CpuScope::enter(&ring, &clock, id_root, 1, 0, 10);
            clock.advance(200);
            recurse(2, &ring, &clock, id_rec); // 3 calls * 100 ns = 300 ns total
            assert_eq!(early_return_fn(true, &ring, &clock, id_early), 1); // 50 ns
            {
                let _w = WaitScope::enter(&ring, &clock, id_wait, 1, 0, 10);
                clock.advance(400);
            }
            // Simulate a lost end event (begin without end).
            let _ = ring.push(
                RecordKind::ScopeBegin,
                id_lost,
                1,
                0,
                10,
                clock.now_ticks(),
                0,
            );
            clock.advance(999);
        } // root closes cleanly; inner unclosed `lost_scope` must be flagged incomplete!

        let mut recs = [TraceRecord::EMPTY; 64];
        let rep = ring.drain(&mut recs);
        let conv = TickConverter::new(1_000_000_000, 64).unwrap();
        let profile = analyze_cpu_trace(&recs[..rep.drained], conv, |id| {
            names.get(id).map(str::to_string)
        });

        assert_eq!(profile.incomplete_scopes, 1);
        assert_eq!(profile.total_wait_ns, 400);

        let rec_hs = profile
            .hotspots
            .iter()
            .find(|h| h.name == "recurse")
            .unwrap();
        assert_eq!(rec_hs.calls, 3);
        // Outer recursion span is 300 ns (not 300+200+100 = 600!).
        assert_eq!(rec_hs.inclusive_ns, 300);
        assert_eq!(rec_hs.exclusive_ns, 300);

        let early_hs = profile.hotspots.iter().find(|h| h.name == "early").unwrap();
        assert_eq!(early_hs.calls, 1);
        assert_eq!(early_hs.exclusive_ns, 50);

        // Lost scope must NOT appear in hotspot sums.
        assert!(profile.hotspots.iter().all(|h| h.name != "lost_scope"));
    }

    #[test]
    fn overlapping_threads_do_not_duplicate_wall_time_and_detect_migration() {
        let conv = TickConverter::new(1_000_000_000, 64).unwrap();
        let recs = [
            // Thread 0: [0..1000] task 77
            TraceRecord {
                sequence: 0,
                timestamp_ticks: 0,
                value: 0,
                frame: 1,
                task_id: 77,
                producer_id: 0,
                name_id: 1,
                slot: 0,
                kind: RecordKind::ScopeBegin as u8,
                flags: 0,
                _pad: 0,
            },
            TraceRecord {
                sequence: 1,
                timestamp_ticks: 1000,
                value: 1000,
                frame: 1,
                task_id: 77,
                producer_id: 0,
                name_id: 1,
                slot: 0,
                kind: RecordKind::ScopeEnd as u8,
                flags: 0,
                _pad: 0,
            },
            // Thread 1: [200..1200] overlapping! And task 77 migrated from producer 0 -> 1.
            TraceRecord {
                sequence: 0,
                timestamp_ticks: 200,
                value: 0,
                frame: 1,
                task_id: 77,
                producer_id: 1,
                name_id: 2,
                slot: 0,
                kind: RecordKind::ScopeBegin as u8,
                flags: 0,
                _pad: 0,
            },
            TraceRecord {
                sequence: 1,
                timestamp_ticks: 1200,
                value: 1000,
                frame: 1,
                task_id: 77,
                producer_id: 1,
                name_id: 2,
                slot: 0,
                kind: RecordKind::ScopeEnd as u8,
                flags: 0,
                _pad: 0,
            },
        ];

        let profile = analyze_cpu_trace(&recs, conv, |id| Some(format!("job_{id}")));
        assert_eq!(profile.total_work_ns, 2000);
        // Wall time is union([0,1000], [200,1200]) = 1200, NOT 2000!
        assert_eq!(profile.wall_work_ns, 1200);
        assert_eq!(profile.observed_critical_path_ns, 1000);
        assert_eq!(profile.migrations.len(), 1);
        assert_eq!(profile.migrations[0].task_id, 77);
        assert_eq!(
            (
                profile.migrations[0].from_producer,
                profile.migrations[0].to_producer
            ),
            (0, 1)
        );
    }
}
