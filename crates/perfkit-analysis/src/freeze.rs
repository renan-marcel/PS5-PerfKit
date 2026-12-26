// SPDX-License-Identifier: MIT OR Apache-2.0
//! Host Freeze Incident Analyzer (`10-FREEZE`).
//!
//! Converts lock-free [`FreezeJournal`] dumps into structured incident reports
//! separating confirmed milestones from observational gaps (never fabricating a
//! GPU execution stage without a confirmed marker).

use perfkit_trace::freeze::{
    DEFAULT_FREEZE_LIMIT_NS, FrameMilestones, FreezeCategory, FreezeEvent, FreezeJournal,
    FreezeJudge, FreezeVerdict,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimelineEntry {
    pub timestamp_ns: u64,
    pub frame: u32,
    pub slot: u8,
    pub step: String,
    pub value: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FreezeIncidentReport {
    pub category: String,
    pub silence_ns: u64,
    pub recovered_after_ns: Option<u64>,
    pub frame_started: u32,
    pub frame_recorded: u32,
    pub frame_submitted: u32,
    pub frame_confirmed: u32,
    pub frame_presented: u32,
    pub pipelines_compiled: u32,
    pub io_inflight: u32,
    pub telemetry_disconnected: bool,
    pub confirmed_fact: String,
    pub observational_gaps: Vec<String>,
    pub timeline: Vec<TimelineEntry>,
}

fn category_name(cat: FreezeCategory) -> &'static str {
    match cat {
        FreezeCategory::CpuStall => "cpu_stall",
        FreezeCategory::GpuFenceWait => "gpu_fence_wait",
        FreezeCategory::DisplayAcquireWait => "display_acquire_wait",
        FreezeCategory::DisplayPresentWait => "display_present_wait",
        FreezeCategory::IoOrPipelineWait => "io_or_pipeline_wait",
        FreezeCategory::TelemetryLoss => "telemetry_loss",
        FreezeCategory::BetweenFrames => "between_frames",
    }
}

/// Build a bounded incident report from a live or dumped [`FreezeJournal`] without
/// taking any producer locks.
pub fn build_freeze_report<const ROOM: usize, const MAX_THREADS: usize>(
    journal: &FreezeJournal<ROOM, MAX_THREADS>,
    verdict: FreezeVerdict,
    recovered_after_ns: Option<u64>,
    max_timeline_events: usize,
) -> Option<FreezeIncidentReport> {
    let FreezeVerdict::Stopped {
        at,
        milestones,
        silence_ns,
        category,
    } = verdict
    else {
        return None;
    };

    let limit = max_timeline_events.min(ROOM);
    let mut raw = vec![FreezeEvent::EMPTY; limit];
    let n = journal.read_recent(&mut raw);
    let timeline = raw[..n]
        .iter()
        .map(|e| TimelineEntry {
            timestamp_ns: e.timestamp_ns,
            frame: e.frame,
            slot: e.slot,
            step: e.step.label().into(),
            value: e.value,
        })
        .collect();

    let mut gaps = Vec::new();
    let confirmed_fact = match category {
        FreezeCategory::GpuFenceWait => {
            gaps.push(
                "exact GPU shader/pass stage is unconfirmed without a confirmed GPU breadcrumb marker"
                    .into(),
            );
            format!(
                "CPU blocked waiting on fence for frame {} (last confirmed finished frame: {})",
                at.frame, milestones.confirmed
            )
        }
        FreezeCategory::TelemetryLoss => {
            gaps.push(
                "telemetry channel disconnected or dropped events; real hang not proven".into(),
            );
            format!(
                "telemetry loss observed at frame {} after last step '{}'",
                at.frame,
                at.step.label()
            )
        }
        FreezeCategory::DisplayPresentWait | FreezeCategory::DisplayAcquireWait => {
            gaps.push("physical scanout state not directly observable from API return".into());
            format!(
                "display API wait '{}' exceeded threshold at frame {}",
                at.step.label(),
                at.frame
            )
        }
        FreezeCategory::CpuStall => format!(
            "CPU made no progress past '{}' at frame {}",
            at.step.label(),
            at.frame
        ),
        FreezeCategory::IoOrPipelineWait => format!(
            "long load/I/O/pipeline step '{}' at frame {} (pipelines={}, io_inflight={})",
            at.step.label(),
            at.frame,
            journal.pipelines_compiled(),
            journal.io_inflight()
        ),
        FreezeCategory::BetweenFrames => format!(
            "no progress between frames after '{}' at frame {}",
            at.step.label(),
            at.frame
        ),
    };

    let FrameMilestones {
        started,
        recorded,
        submitted,
        confirmed,
        presented,
    } = milestones;

    Some(FreezeIncidentReport {
        category: category_name(category).into(),
        silence_ns,
        recovered_after_ns,
        frame_started: started,
        frame_recorded: recorded,
        frame_submitted: submitted,
        frame_confirmed: confirmed,
        frame_presented: presented,
        pipelines_compiled: journal.pipelines_compiled(),
        io_inflight: journal.io_inflight(),
        telemetry_disconnected: journal.telemetry_disconnected(),
        confirmed_fact,
        observational_gaps: gaps,
        timeline,
    })
}

/// Evaluate a journal at `now_ns` using a fresh judge with `limit_ns` (default 2 s).
pub fn inspect_journal_for_freeze<const ROOM: usize, const MAX_THREADS: usize>(
    journal: &FreezeJournal<ROOM, MAX_THREADS>,
    now_ns: u64,
    limit_ns: Option<u64>,
) -> Option<FreezeIncidentReport> {
    let mut judge = FreezeJudge::new(limit_ns.unwrap_or(DEFAULT_FREEZE_LIMIT_NS));
    let verdict = judge.poll(journal, now_ns)?;
    build_freeze_report(journal, verdict, None, 32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use perfkit_trace::freeze::FreezeStep;
    use std::sync::{Arc, Mutex};

    #[test]
    fn dump_succeeds_immediately_while_producer_holds_unrelated_lock() {
        let journal = Arc::new(FreezeJournal::<32, 4>::new());
        let producer_lock = Arc::new(Mutex::new(()));
        let j_prod = journal.clone();
        let lock_prod = producer_lock.clone();

        // Simulate producer holding its own lock while blocked on a fence wait.
        let _guard = lock_prod.lock().unwrap();
        j_prod.note(100_000_000, 10, 0, FreezeStep::FrameStart, 0);
        j_prod.note(102_000_000, 10, 0, FreezeStep::Recorded, 0);
        j_prod.note(103_000_000, 10, 0, FreezeStep::Submitted, 0);
        j_prod.note(104_000_000, 10, 0, FreezeStep::FenceWait, 0);
        j_prod.heartbeat(0, 104_000_000);

        // Watchdog thread dumps journal without ever touching `producer_lock`.
        let report = std::thread::scope(|s| {
            let j_watch = journal.clone();
            s.spawn(move || {
                inspect_journal_for_freeze(&j_watch, 2_500_000_000, Some(DEFAULT_FREEZE_LIMIT_NS))
            })
            .join()
            .unwrap()
        })
        .expect("expected freeze report");

        assert_eq!(report.category, "gpu_fence_wait");
        assert_eq!(report.frame_submitted, 10);
        assert_eq!(report.frame_confirmed, 0);
        assert!(
            report
                .observational_gaps
                .iter()
                .any(|g| g.contains("GPU shader/pass stage is unconfirmed"))
        );
        assert_eq!(report.timeline.len(), 4);
    }
}
