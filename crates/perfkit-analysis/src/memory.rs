// SPDX-License-Identifier: MIT OR Apache-2.0
//! Host Memory Analyzer (`09-MEM`): pool snapshots (Title vs Payload vs partial failure),
//! parent/child suballocation attribution without double counting, warmed-cache vs
//! sustained multi-cycle leak detection, and fragmentation diagnostics.

use perfkit_trace::memory::{
    DirectPoolSnapshot, FlexiblePoolSnapshot, HeapPoolSnapshot, OwnerStats, SnapshotPhase,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SerializableOwner {
    pub owner_id: u16,
    pub name: String,
    pub parent_id: Option<u16>,
    pub reserved_bytes: u64,
    pub live_bytes: u64,
    pub peak_bytes: u64,
    pub allocs: u64,
    pub frees: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemorySnapshotRecord {
    pub snapshot_id: String,
    pub cycle: u32,
    pub frame: u32,
    pub phase: SnapshotPhase,
    pub is_payload: bool,
    pub direct: Option<DirectPoolSnapshot>,
    pub flexible: Option<FlexiblePoolSnapshot>,
    pub heap: Option<HeapPoolSnapshot>,
    pub owners: Vec<SerializableOwner>,
    pub pool_errors: Vec<String>,
}

impl MemorySnapshotRecord {
    /// Total top-level reserved bytes (excludes child suballocations to prevent double counting).
    pub fn top_level_reserved_bytes(&self) -> u64 {
        self.owners
            .iter()
            .filter(|o| o.parent_id.is_none())
            .map(|o| o.reserved_bytes)
            .sum()
    }

    /// Total live bytes across all leaf/tracked owners.
    pub fn total_live_bytes(&self) -> u64 {
        self.owners.iter().map(|o| o.live_bytes).sum()
    }

    /// External fragmentation index of the direct pool (`1.0 - largest / free`), if available.
    pub fn direct_fragmentation_ratio(&self) -> Option<f64> {
        let d = self.direct?;
        if d.free_bytes == 0 {
            return Some(0.0);
        }
        Some(1.0 - (d.largest_free_bytes as f64) / (d.free_bytes as f64))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn from_owner_slice(
        snapshot_id: impl Into<String>,
        cycle: u32,
        frame: u32,
        phase: SnapshotPhase,
        is_payload: bool,
        direct: Option<DirectPoolSnapshot>,
        flexible: Option<FlexiblePoolSnapshot>,
        heap: Option<HeapPoolSnapshot>,
        owners: &[OwnerStats],
        name_lookup: impl Fn(u16) -> String,
    ) -> Self {
        let mut pool_errors = Vec::new();
        if direct.is_none() {
            pool_errors.push("direct_pool_unavailable".into());
        } else if is_payload && direct.is_some_and(|d| d.total_bytes.is_none()) {
            pool_errors.push("payload_direct_total_unavailable_expected".into());
        }
        if flexible.is_none() {
            pool_errors.push("flexible_pool_unavailable".into());
        }
        Self {
            snapshot_id: snapshot_id.into(),
            cycle,
            frame,
            phase,
            is_payload,
            direct,
            flexible,
            heap,
            owners: owners
                .iter()
                .map(|o| SerializableOwner {
                    owner_id: o.owner_id,
                    name: name_lookup(o.owner_id),
                    parent_id: o.parent_id,
                    reserved_bytes: o.reserved_bytes,
                    live_bytes: o.live_bytes,
                    peak_bytes: o.peak_bytes,
                    allocs: o.allocs,
                    frees: o.frees,
                })
                .collect(),
            pool_errors,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnerDelta {
    pub owner_id: u16,
    pub name: String,
    pub parent_id: Option<u16>,
    pub reserved_delta_bytes: i128,
    pub live_delta_bytes: i128,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotDiff {
    pub before_id: String,
    pub after_id: String,
    pub direct_free_delta_bytes: Option<i128>,
    pub flexible_available_delta_bytes: Option<i128>,
    pub heap_in_use_delta_bytes: Option<i128>,
    pub heap_mapped_delta_bytes: Option<i128>,
    pub top_level_reserved_delta_bytes: i128,
    pub total_live_delta_bytes: i128,
    pub owner_deltas: Vec<OwnerDelta>,
}

pub fn compare_snapshots(
    before: &MemorySnapshotRecord,
    after: &MemorySnapshotRecord,
) -> SnapshotDiff {
    let diff_opt = |a: Option<u64>, b: Option<u64>| match (a, b) {
        (Some(x), Some(y)) => Some(i128::from(y) - i128::from(x)),
        _ => None,
    };

    let mut before_map: BTreeMap<u16, &SerializableOwner> = BTreeMap::new();
    for o in &before.owners {
        before_map.insert(o.owner_id, o);
    }
    let mut after_map: BTreeMap<u16, &SerializableOwner> = BTreeMap::new();
    for o in &after.owners {
        after_map.insert(o.owner_id, o);
    }

    let mut all_ids: Vec<u16> = before_map.keys().chain(after_map.keys()).copied().collect();
    all_ids.sort_unstable();
    all_ids.dedup();

    let mut owner_deltas = Vec::new();
    for id in all_ids {
        let b = before_map.get(&id).copied();
        let a = after_map.get(&id).copied();
        let name = a
            .or(b)
            .map(|o| o.name.clone())
            .unwrap_or_else(|| format!("owner_{id}"));
        let parent_id = a.or(b).and_then(|o| o.parent_id);
        let res_d = i128::from(a.map_or(0, |o| o.reserved_bytes))
            - i128::from(b.map_or(0, |o| o.reserved_bytes));
        let live_d =
            i128::from(a.map_or(0, |o| o.live_bytes)) - i128::from(b.map_or(0, |o| o.live_bytes));
        if res_d != 0 || live_d != 0 {
            owner_deltas.push(OwnerDelta {
                owner_id: id,
                name,
                parent_id,
                reserved_delta_bytes: res_d,
                live_delta_bytes: live_d,
            });
        }
    }
    owner_deltas.sort_by_key(|x| std::cmp::Reverse(x.live_delta_bytes.abs()));

    SnapshotDiff {
        before_id: before.snapshot_id.clone(),
        after_id: after.snapshot_id.clone(),
        direct_free_delta_bytes: diff_opt(
            before.direct.map(|d| d.free_bytes),
            after.direct.map(|d| d.free_bytes),
        ),
        flexible_available_delta_bytes: diff_opt(
            before.flexible.map(|f| f.available_bytes),
            after.flexible.map(|f| f.available_bytes),
        ),
        heap_in_use_delta_bytes: diff_opt(
            before.heap.map(|h| h.in_use_bytes),
            after.heap.map(|h| h.in_use_bytes),
        ),
        heap_mapped_delta_bytes: diff_opt(
            before.heap.map(|h| h.mapped_bytes),
            after.heap.map(|h| h.mapped_bytes),
        ),
        top_level_reserved_delta_bytes: i128::from(after.top_level_reserved_bytes())
            - i128::from(before.top_level_reserved_bytes()),
        total_live_delta_bytes: i128::from(after.total_live_bytes())
            - i128::from(before.total_live_bytes()),
        owner_deltas,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum RetentionVerdict {
    /// Post-unload memory returns to baseline across cycles.
    Stable,
    /// Only cycle 0 -> 1 grew (e.g. warmed cache / lazy arena), then stabilized.
    WarmupCacheRetention,
    /// Sustained multi-cycle growth after warmup (`>= 2` post-warmup growth steps).
    SuspectedLeak,
    /// Fewer than 2 comparable post-unload/post-fence cycles available.
    InsufficientCycles,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RetentionAnalysis {
    pub cycles_evaluated: usize,
    pub verdict: RetentionVerdict,
    pub post_warmup_growth_bytes: i128,
    pub suspect_owners: Vec<OwnerDelta>,
    pub max_fragmentation_ratio: Option<f64>,
    pub notes: Vec<String>,
}

/// Evaluate post-unload/post-fence memory retention across repeated scene cycles.
/// Never classifies a single cycle-0 -> cycle-1 difference as a leak.
pub fn analyze_retention_cycles(snapshots: &[MemorySnapshotRecord]) -> RetentionAnalysis {
    let mut post: Vec<&MemorySnapshotRecord> = snapshots
        .iter()
        .filter(|s| {
            matches!(
                s.phase,
                SnapshotPhase::PostUnload | SnapshotPhase::PostFence
            )
        })
        .collect();
    post.sort_by_key(|s| s.cycle);

    let max_frag = post
        .iter()
        .filter_map(|s| s.direct_fragmentation_ratio())
        .reduce(f64::max);

    if post.len() < 2 {
        return RetentionAnalysis {
            cycles_evaluated: post.len(),
            verdict: RetentionVerdict::InsufficientCycles,
            post_warmup_growth_bytes: 0,
            suspect_owners: Vec::new(),
            max_fragmentation_ratio: max_frag,
            notes: vec!["need at least 2 post-unload/post-fence cycles; never classify a single diff as a leak".into()],
        };
    }

    let metric = |s: &MemorySnapshotRecord| -> u64 {
        let live = s.total_live_bytes();
        if live > 0 {
            live
        } else {
            s.heap.map_or(0, |h| h.in_use_bytes)
        }
    };

    if post.len() == 2 {
        // A single jump between cycle 0 and cycle 1 could simply be a warmed cache.
        let delta = i128::from(metric(post[1])) - i128::from(metric(post[0]));
        let verdict = if delta == 0 {
            RetentionVerdict::Stable
        } else {
            RetentionVerdict::WarmupCacheRetention
        };
        return RetentionAnalysis {
            cycles_evaluated: 2,
            verdict,
            post_warmup_growth_bytes: 0,
            suspect_owners: Vec::new(),
            max_fragmentation_ratio: max_frag,
            notes: vec![format!(
                "only 2 cycles (delta={delta} B); requires >=3 cycles to distinguish leak from warmed cache"
            )],
        };
    }

    // Compare post-warmup cycles: index 1..N-1.
    let mut positive_steps = 0usize;
    let total_steps = post.len() - 2;
    for win in post[1..].windows(2) {
        if metric(win[1]) > metric(win[0]) {
            positive_steps += 1;
        }
    }
    let warmup_delta = i128::from(metric(post[1])) - i128::from(metric(post[0]));
    let post_warmup_growth = i128::from(metric(post[post.len() - 1])) - i128::from(metric(post[1]));
    let post_diff = compare_snapshots(post[1], post[post.len() - 1]);
    let suspect_owners: Vec<OwnerDelta> = post_diff
        .owner_deltas
        .into_iter()
        .filter(|d| d.live_delta_bytes > 0 || d.reserved_delta_bytes > 0)
        .collect();

    let mut notes = Vec::new();
    let verdict = if post_warmup_growth > 0 && positive_steps >= 2 && positive_steps == total_steps
    {
        notes.push(format!(
            "monotonic post-warmup growth across {positive_steps} consecutive cycles (+{post_warmup_growth} B)"
        ));
        RetentionVerdict::SuspectedLeak
    } else if post_warmup_growth == 0 && warmup_delta > 0 {
        notes.push(format!(
            "cycle 0->1 grew by +{warmup_delta} B (warmed cache/arena) then stayed flat across {} cycles",
            post.len() - 1
        ));
        RetentionVerdict::WarmupCacheRetention
    } else if post_warmup_growth <= 0 {
        RetentionVerdict::Stable
    } else {
        notes.push(format!(
            "non-monotonic post-warmup fluctuation (+{post_warmup_growth} B, {positive_steps}/{total_steps} rising steps); collect more cycles"
        ));
        RetentionVerdict::WarmupCacheRetention
    };

    RetentionAnalysis {
        cycles_evaluated: post.len(),
        verdict,
        post_warmup_growth_bytes: post_warmup_growth,
        suspect_owners,
        max_fragmentation_ratio: max_frag,
        notes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_snap(
        cycle: u32,
        is_payload: bool,
        direct: Option<DirectPoolSnapshot>,
        flexible: Option<FlexiblePoolSnapshot>,
        arena_res: u64,
        tex_live: u64,
    ) -> MemorySnapshotRecord {
        let owners = [
            OwnerStats {
                owner_id: 0,
                parent_id: None,
                reserved_bytes: arena_res,
                live_bytes: 0,
                peak_bytes: 0,
                allocs: 1,
                frees: 0,
            },
            OwnerStats {
                owner_id: 1,
                parent_id: Some(0),
                reserved_bytes: 0,
                live_bytes: tex_live,
                peak_bytes: tex_live,
                allocs: cycle as u64 + 1,
                frees: 0,
            },
        ];
        MemorySnapshotRecord::from_owner_slice(
            format!("snap-{cycle}"),
            cycle,
            cycle * 100,
            SnapshotPhase::PostUnload,
            is_payload,
            direct,
            flexible,
            None,
            &owners,
            |id| {
                if id == 0 {
                    "gpu_arena".into()
                } else {
                    "textures".into()
                }
            },
        )
    }

    #[test]
    fn handles_payload_without_total_title_with_total_and_partial_failure() {
        let payload = mk_snap(
            0,
            true,
            Some(DirectPoolSnapshot {
                total_bytes: None,
                free_bytes: 58_556_416,
                largest_free_bytes: 56_623_104,
                free_ranges: 2,
            }),
            Some(FlexiblePoolSnapshot {
                configured_bytes: 448 << 20,
                available_bytes: 403 << 20,
            }),
            32 << 20,
            8 << 20,
        );
        assert_eq!(payload.direct.unwrap().total_bytes, None);
        assert!(
            payload
                .pool_errors
                .iter()
                .any(|e| e.contains("payload_direct_total"))
        );
        // Parent reservation only (32 MiB), not double-counted with child 8 MiB.
        assert_eq!(payload.top_level_reserved_bytes(), 32 << 20);

        let title = mk_snap(
            0,
            false,
            Some(DirectPoolSnapshot {
                total_bytes: Some(12_884_901_888),
                free_bytes: 12_882_804_736,
                largest_free_bytes: 12_882_804_736,
                free_ranges: 1,
            }),
            Some(FlexiblePoolSnapshot {
                configured_bytes: 448 << 20,
                available_bytes: 420 << 20,
            }),
            64 << 20,
            16 << 20,
        );
        assert_eq!(title.direct.unwrap().total_bytes, Some(12_884_901_888));
        assert!(title.pool_errors.is_empty());

        // Partial failure: direct unavailable, flexible available.
        let partial = mk_snap(
            0,
            false,
            None,
            Some(FlexiblePoolSnapshot {
                configured_bytes: 448 << 20,
                available_bytes: 400 << 20,
            }),
            0,
            0,
        );
        assert!(partial.direct.is_none());
        assert!(partial.flexible.is_some());
        assert!(
            partial
                .pool_errors
                .contains(&"direct_pool_unavailable".to_string())
        );
    }

    #[test]
    fn distinguishes_warmed_cache_from_sustained_multi_cycle_leak() {
        let flex = Some(FlexiblePoolSnapshot {
            configured_bytes: 448 << 20,
            available_bytes: 400 << 20,
        });
        // Warmed cache: cycle 0 -> 1 grows by +16 MiB, then cycles 1, 2, 3 stay flat!
        let warm = [
            mk_snap(0, false, None, flex, 64 << 20, 10 << 20),
            mk_snap(1, false, None, flex, 64 << 20, 26 << 20),
            mk_snap(2, false, None, flex, 64 << 20, 26 << 20),
            mk_snap(3, false, None, flex, 64 << 20, 26 << 20),
        ];
        let warm_rep = analyze_retention_cycles(&warm);
        assert_eq!(warm_rep.verdict, RetentionVerdict::WarmupCacheRetention);
        assert_eq!(warm_rep.post_warmup_growth_bytes, 0);

        // Two cycles only: NEVER classify a single diff as a leak.
        let single_diff = analyze_retention_cycles(&warm[..2]);
        assert_ne!(single_diff.verdict, RetentionVerdict::SuspectedLeak);

        // Sustained leak across cycles 1 -> 2 -> 3 -> 4 (+4 MiB each).
        let leaking = [
            mk_snap(0, false, None, flex, 64 << 20, 10 << 20),
            mk_snap(1, false, None, flex, 64 << 20, 14 << 20),
            mk_snap(2, false, None, flex, 64 << 20, 18 << 20),
            mk_snap(3, false, None, flex, 64 << 20, 22 << 20),
        ];
        let leak_rep = analyze_retention_cycles(&leaking);
        assert_eq!(leak_rep.verdict, RetentionVerdict::SuspectedLeak);
        assert_eq!(leak_rep.post_warmup_growth_bytes, i128::from(8u64 << 20));
        assert_eq!(leak_rep.suspect_owners[0].name, "textures");
    }
}
