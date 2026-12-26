// SPDX-License-Identifier: MIT OR Apache-2.0
//! Benchmark A/B Comparison & Regression Detector (`11-AB`).
//!
//! Classifies comparable sessions into `Improved`, `Regressed`, `Stable`,
//! `Inconclusive`, or `Incompatible` while enforcing:
//! - Hardware, scenario, resolution, render scale, protocol, and effective mode compatibility.
//! - Separation of cold creation (`series[0].create_ns`), warm creation (`series[1..].create_ns`),
//!   and steady-state measured frames.
//! - Zero-safe relative delta computation.
//! - Repetition dispersion check (noise > signal => `Inconclusive`).
//! - Tail regression guard (p50 gain cannot hide p99/stutter regression).
//! - Visual quality gate (divergent quality blocks approval).
//! - Special path-tracing metric (`samples_per_pixel`, e.g. total time to 64 SPP).
//! - Alternating A/B vs B/A order-bias detection.

use crate::pacing::{
    FrameBudgetTarget, PacingConfig, analyze_session_pacing, nearest_rank_percentile,
};
use perfkit_protocol::SessionDocument;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Verdict {
    Improved,
    Regressed,
    Stable,
    Inconclusive,
    Incompatible,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ComparisonThresholds {
    /// Minimum relative improvement (%) required to declare IMPROVED (default 3.0%).
    pub improve_pct: f64,
    /// Relative worsening (%) that triggers REGRESSED (default 3.0%).
    pub regress_pct: f64,
    /// Relative p99 worsening (%) that triggers REGRESSED even if p50 improves (default 3.0%).
    pub p99_regress_pct: f64,
    /// Memory growth (%) that triggers REGRESSED (default 5.0%).
    pub memory_regress_pct: f64,
    /// Absolute stutter increase allowed before REGRESSED (default 1).
    pub max_stutter_increase: isize,
    /// Minimum measured frames required to avoid INCONCLUSIVE on steady-state timings.
    pub min_measured_frames: usize,
    /// Target frame budget used for pacing & stutter counts.
    pub target_fps: FrameBudgetTarget,
    /// Require identical protocol (`warmup`, `frames`, `repeats`) for comparability.
    pub require_same_protocol: bool,
}

impl Default for ComparisonThresholds {
    fn default() -> Self {
        Self {
            improve_pct: 3.0,
            regress_pct: 3.0,
            p99_regress_pct: 3.0,
            memory_regress_pct: 5.0,
            max_stutter_increase: 1,
            min_measured_frames: 60,
            target_fps: FrameBudgetTarget::Fps60,
            require_same_protocol: true,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MetricDelta {
    pub name: String,
    pub unit: String,
    pub baseline: Option<f64>,
    pub candidate: Option<f64>,
    pub abs_delta: Option<f64>,
    /// Percentage change `(candidate - baseline) / baseline * 100.0`; `None` if `baseline == 0`.
    pub rel_delta_pct: Option<f64>,
    /// Spread across repetitions `(max - min) / median * 100.0` (max of baseline/candidate).
    pub repeat_spread_pct: Option<f64>,
    pub verdict: Verdict,
    pub note: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AbComparisonReport {
    pub scenario: String,
    pub baseline_build_id: String,
    pub candidate_build_id: String,
    pub baseline_hardware: String,
    pub candidate_hardware: String,
    pub overall_verdict: Verdict,
    pub compatibility_issues: Vec<String>,
    pub reasons: Vec<String>,
    pub metrics: Vec<MetricDelta>,
}

fn safe_rel_pct(base: f64, cand: f64) -> Option<f64> {
    if base.abs() <= f64::EPSILON {
        None
    } else {
        Some(((cand - base) / base) * 100.0)
    }
}

fn repeat_spread_pct(per_series_medians: &[f64]) -> Option<f64> {
    if per_series_medians.len() < 2 {
        return None;
    }
    let mut vals = per_series_medians.to_vec();
    vals.sort_by(|a, b| a.total_cmp(b));
    let med = vals[vals.len() / 2];
    if med.abs() <= f64::EPSILON {
        return None;
    }
    let min_v = vals[0];
    let max_v = *vals.last().unwrap();
    Some(((max_v - min_v) / med) * 100.0)
}

fn classify_lower_is_better(
    name: &str,
    unit: &str,
    base: Option<f64>,
    cand: Option<f64>,
    spread_pct: Option<f64>,
    improve_pct: f64,
    regress_pct: f64,
) -> MetricDelta {
    let (Some(b), Some(c)) = (base, cand) else {
        return MetricDelta {
            name: name.into(),
            unit: unit.into(),
            baseline: base,
            candidate: cand,
            abs_delta: None,
            rel_delta_pct: None,
            repeat_spread_pct: spread_pct,
            verdict: Verdict::Inconclusive,
            note: Some("metric unavailable on baseline or candidate".into()),
        };
    };
    let abs = c - b;
    let rel = safe_rel_pct(b, c);
    let Some(rel_pct) = rel else {
        let verdict = if abs.abs() <= f64::EPSILON {
            Verdict::Stable
        } else {
            Verdict::Inconclusive
        };
        return MetricDelta {
            name: name.into(),
            unit: unit.into(),
            baseline: Some(b),
            candidate: Some(c),
            abs_delta: Some(abs),
            rel_delta_pct: None,
            repeat_spread_pct: spread_pct,
            verdict,
            note: Some("baseline is zero; relative delta undefined".into()),
        };
    };

    // If repetition noise exceeds the observed effect size, refuse to call Improved/Regressed.
    if let Some(spread) = spread_pct {
        if spread > rel_pct.abs() && rel_pct.abs() >= improve_pct.min(regress_pct) {
            return MetricDelta {
                name: name.into(),
                unit: unit.into(),
                baseline: Some(b),
                candidate: Some(c),
                abs_delta: Some(abs),
                rel_delta_pct: Some(rel_pct),
                repeat_spread_pct: Some(spread),
                verdict: Verdict::Inconclusive,
                note: Some(format!(
                    "repetition spread ({spread:.2}%) exceeds observed delta ({:.2}%)",
                    rel_pct.abs()
                )),
            };
        }
    }

    let verdict = if rel_pct >= regress_pct {
        Verdict::Regressed
    } else if rel_pct <= -improve_pct {
        Verdict::Improved
    } else {
        Verdict::Stable
    };

    MetricDelta {
        name: name.into(),
        unit: unit.into(),
        baseline: Some(b),
        candidate: Some(c),
        abs_delta: Some(abs),
        rel_delta_pct: Some(rel_pct),
        repeat_spread_pct: spread_pct,
        verdict,
        note: None,
    }
}

fn collect_frame_metric(
    doc: &SessionDocument,
    pick: impl Fn(&perfkit_protocol::FrameRecord) -> Option<u64>,
) -> (Option<f64>, Option<f64>) {
    let mut all = Vec::new();
    let mut per_series = Vec::new();
    for s in &doc.series {
        let mut s_vals: Vec<u64> = s
            .frames
            .iter()
            .filter(|f| f.measured)
            .filter_map(&pick)
            .collect();
        if !s_vals.is_empty() {
            s_vals.sort_unstable();
            if let Some(p50) = nearest_rank_percentile(&s_vals, 50.0) {
                per_series.push(p50 as f64);
            }
            all.extend_from_slice(&s_vals);
        }
    }
    if all.is_empty() {
        return (None, None);
    }
    all.sort_unstable();
    let p50 = nearest_rank_percentile(&all, 50.0).map(|v| v as f64);
    (p50, repeat_spread_pct(&per_series))
}

/// Time until path-tracing reaches `samples_per_pixel` (e.g. 64 SPP), in ns.
fn path_tracing_total_ns(doc: &SessionDocument) -> Option<(u64, f64)> {
    let mut spp: Option<u64> = None;
    let mut totals = Vec::new();
    for s in &doc.series {
        let Some(&samples) = s.counters.get("samples_per_pixel") else {
            continue;
        };
        spp = Some(samples);
        let mut total_ns: u128 = 0;
        for (idx, f) in s.frames.iter().enumerate() {
            let dt = f.interval_ns.unwrap_or_else(|| {
                if idx == 0 {
                    f.cpu_ns.unwrap_or(0) + f.wait_ns.unwrap_or(0) + f.present_ns.unwrap_or(0)
                } else {
                    0
                }
            });
            total_ns += u128::from(dt);
        }
        totals.push(total_ns as f64);
    }
    if totals.is_empty() {
        return None;
    }
    totals.sort_by(|a, b| a.total_cmp(b));
    Some((spp?, totals[totals.len() / 2]))
}

/// Compare baseline and candidate sessions with strict comparability guards.
pub fn compare_sessions(
    baseline: &SessionDocument,
    candidate: &SessionDocument,
    thresholds: ComparisonThresholds,
) -> AbComparisonReport {
    let mut compat = Vec::new();

    if baseline.scenario != candidate.scenario || baseline.load != candidate.load {
        compat.push(format!(
            "scenario/load mismatch: '{}'/'{}' vs '{}'/'{}'",
            baseline.scenario, baseline.load, candidate.scenario, candidate.load
        ));
    }
    if baseline.hardware != candidate.hardware {
        compat.push(format!(
            "hardware mismatch: '{}' vs '{}' (cross-hardware comparison is invalid for performance approval)",
            baseline.hardware, candidate.hardware
        ));
    }
    if baseline.resolution != candidate.resolution {
        compat.push(format!(
            "resolution mismatch: {}x{} vs {}x{}",
            baseline.resolution[0],
            baseline.resolution[1],
            candidate.resolution[0],
            candidate.resolution[1]
        ));
    }
    if baseline.render_scale != candidate.render_scale {
        compat.push(format!(
            "render_scale mismatch: {:?} vs {:?}",
            baseline.render_scale, candidate.render_scale
        ));
    }
    if thresholds.require_same_protocol
        && (baseline.warmup_frames != candidate.warmup_frames
            || baseline.measured_frames != candidate.measured_frames
            || baseline.repeats != candidate.repeats)
    {
        compat.push(format!(
            "protocol mismatch: {}+{}x{} vs {}+{}x{}",
            baseline.warmup_frames,
            baseline.measured_frames,
            baseline.repeats,
            candidate.warmup_frames,
            candidate.measured_frames,
            candidate.repeats
        ));
    }
    if !baseline.complete || !candidate.complete {
        compat.push(format!(
            "incomplete capture: baseline.complete={}, candidate.complete={}",
            baseline.complete, candidate.complete
        ));
    }
    if baseline.omitted_reason.is_some() || candidate.omitted_reason.is_some() {
        compat.push(format!(
            "omitted run: baseline={:?}, candidate={:?}",
            baseline.omitted_reason, candidate.omitted_reason
        ));
    }
    if baseline.failure_reason.is_some() || candidate.failure_reason.is_some() {
        compat.push(format!(
            "failed run: baseline={:?}, candidate={:?}",
            baseline.failure_reason, candidate.failure_reason
        ));
    }
    let base_mode = baseline
        .series
        .first()
        .map(|s| s.mode.as_str())
        .unwrap_or("");
    let cand_mode = candidate
        .series
        .first()
        .map(|s| s.mode.as_str())
        .unwrap_or("");
    if base_mode != cand_mode {
        compat.push(format!(
            "effective mode mismatch: '{base_mode}' vs '{cand_mode}'"
        ));
    }

    if !compat.is_empty() {
        return AbComparisonReport {
            scenario: baseline.scenario.clone(),
            baseline_build_id: baseline.build_id.clone(),
            candidate_build_id: candidate.build_id.clone(),
            baseline_hardware: baseline.hardware.clone(),
            candidate_hardware: candidate.hardware.clone(),
            overall_verdict: Verdict::Incompatible,
            compatibility_issues: compat.clone(),
            reasons: compat,
            metrics: Vec::new(),
        };
    }

    let pacing_cfg = PacingConfig::for_target(thresholds.target_fps);
    let base_pace = analyze_session_pacing(baseline, pacing_cfg);
    let cand_pace = analyze_session_pacing(candidate, pacing_cfg);

    let mut reasons = Vec::new();
    let mut metrics = Vec::new();

    // Visual quality gate: check every series quality record if present.
    let mut quality_regressed = false;
    for s in &candidate.series {
        if let Some(q) = &s.quality {
            let failed_flag = q.passed == Some(false);
            let exceeded_tol =
                matches!((q.mean_abs_diff, q.tolerance), (Some(d), Some(t)) if d > t);
            if failed_flag || exceeded_tol {
                quality_regressed = true;
                reasons.push(format!(
                    "visual quality regression in candidate rep {}: mean_abs_diff={:?}, tolerance={:?}, passed={:?}",
                    s.repetition, q.mean_abs_diff, q.tolerance, q.passed
                ));
            }
        }
    }

    // 1. Frame p50 & p99 (steady-state).
    let (base_frame_p50, base_frame_spread) = collect_frame_metric(baseline, |f| f.interval_ns);
    let (cand_frame_p50, cand_frame_spread) = collect_frame_metric(candidate, |f| f.interval_ns);
    let frame_spread = match (base_frame_spread, cand_frame_spread) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    };
    let m_frame_p50 = classify_lower_is_better(
        "frame_p50_ns",
        "ns",
        base_frame_p50,
        cand_frame_p50,
        frame_spread,
        thresholds.improve_pct,
        thresholds.regress_pct,
    );
    let m_frame_p99 = classify_lower_is_better(
        "frame_p99_ns",
        "ns",
        base_pace.p99_ns.map(|v| v as f64),
        cand_pace.p99_ns.map(|v| v as f64),
        None,
        thresholds.improve_pct,
        thresholds.p99_regress_pct,
    );

    // 2. GPU p50 & CPU p50.
    let (base_gpu_p50, base_gpu_spread) = collect_frame_metric(baseline, |f| f.gpu_ns);
    let (cand_gpu_p50, cand_gpu_spread) = collect_frame_metric(candidate, |f| f.gpu_ns);
    let gpu_spread = match (base_gpu_spread, cand_gpu_spread) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    };
    let m_gpu_p50 = classify_lower_is_better(
        "gpu_p50_ns",
        "ns",
        base_gpu_p50,
        cand_gpu_p50,
        gpu_spread,
        thresholds.improve_pct,
        thresholds.regress_pct,
    );

    let (base_cpu_p50, base_cpu_spread) = collect_frame_metric(baseline, |f| f.cpu_ns);
    let (cand_cpu_p50, cand_cpu_spread) = collect_frame_metric(candidate, |f| f.cpu_ns);
    let cpu_spread = match (base_cpu_spread, cand_cpu_spread) {
        (Some(a), Some(b)) => Some(a.max(b)),
        (a, b) => a.or(b),
    };
    let m_cpu_p50 = classify_lower_is_better(
        "cpu_p50_ns",
        "ns",
        base_cpu_p50,
        cand_cpu_p50,
        cpu_spread,
        thresholds.improve_pct,
        thresholds.regress_pct,
    );

    // 3. Stutters.
    let stutter_delta = (cand_pace.stutter_count as isize) - (base_pace.stutter_count as isize);
    let stutter_verdict = if stutter_delta > thresholds.max_stutter_increase {
        Verdict::Regressed
    } else if stutter_delta < -thresholds.max_stutter_increase {
        Verdict::Improved
    } else {
        Verdict::Stable
    };
    let m_stutters = MetricDelta {
        name: "stutter_count".into(),
        unit: "count".into(),
        baseline: Some(base_pace.stutter_count as f64),
        candidate: Some(cand_pace.stutter_count as f64),
        abs_delta: Some(stutter_delta as f64),
        rel_delta_pct: safe_rel_pct(
            base_pace.stutter_count as f64,
            cand_pace.stutter_count as f64,
        ),
        repeat_spread_pct: None,
        verdict: stutter_verdict,
        note: None,
    };

    // 4. Cold startup / first pipeline creation vs warm subsequent creation.
    let base_cold = baseline
        .series
        .first()
        .and_then(|s| s.create_ns)
        .map(|v| v as f64);
    let cand_cold = candidate
        .series
        .first()
        .and_then(|s| s.create_ns)
        .map(|v| v as f64);
    let m_cold_create = classify_lower_is_better(
        "first_create_cold_ns",
        "ns",
        base_cold,
        cand_cold,
        None,
        thresholds.improve_pct,
        thresholds.regress_pct,
    );

    let warm_median = |doc: &SessionDocument| -> Option<f64> {
        let mut vals: Vec<u64> = doc
            .series
            .iter()
            .skip(1)
            .filter_map(|s| s.create_ns)
            .collect();
        if vals.is_empty() {
            return None;
        }
        vals.sort_unstable();
        nearest_rank_percentile(&vals, 50.0).map(|v| v as f64)
    };
    let m_warm_create = classify_lower_is_better(
        "subsequent_create_warm_ns",
        "ns",
        warm_median(baseline),
        warm_median(candidate),
        None,
        thresholds.improve_pct,
        thresholds.regress_pct,
    );

    // 5. Memory (last series current bytes).
    let base_mem = baseline
        .series
        .last()
        .and_then(|s| s.memory.current_bytes)
        .map(|v| v as f64);
    let cand_mem = candidate
        .series
        .last()
        .and_then(|s| s.memory.current_bytes)
        .map(|v| v as f64);
    let m_memory = classify_lower_is_better(
        "memory_current_bytes",
        "bytes",
        base_mem,
        cand_mem,
        None,
        thresholds.memory_regress_pct,
        thresholds.memory_regress_pct,
    );

    // 6. Special path-tracing scenario (e.g., total time until 64 SPP).
    let m_spp = match (
        path_tracing_total_ns(baseline),
        path_tracing_total_ns(candidate),
    ) {
        (Some((spp_b, t_b)), Some((spp_c, t_c))) if spp_b == spp_c => {
            Some(classify_lower_is_better(
                &format!("time_to_{spp_b}_spp_ns"),
                "ns",
                Some(t_b),
                Some(t_c),
                None,
                thresholds.improve_pct,
                thresholds.regress_pct,
            ))
        }
        (Some((spp_b, _)), Some((spp_c, _))) => {
            reasons.push(format!("samples_per_pixel mismatch: {spp_b} vs {spp_c}"));
            return AbComparisonReport {
                scenario: baseline.scenario.clone(),
                baseline_build_id: baseline.build_id.clone(),
                candidate_build_id: candidate.build_id.clone(),
                baseline_hardware: baseline.hardware.clone(),
                candidate_hardware: candidate.hardware.clone(),
                overall_verdict: Verdict::Incompatible,
                compatibility_issues: reasons.clone(),
                reasons,
                metrics: Vec::new(),
            };
        }
        _ => None,
    };

    metrics.push(m_frame_p50.clone());
    metrics.push(m_frame_p99.clone());
    metrics.push(m_gpu_p50.clone());
    metrics.push(m_cpu_p50.clone());
    metrics.push(m_stutters.clone());
    metrics.push(m_memory.clone());
    metrics.push(m_cold_create.clone());
    metrics.push(m_warm_create.clone());
    if let Some(m) = &m_spp {
        metrics.push(m.clone());
    }

    // Overall verdict synthesis.
    let short_series = base_pace.valid_intervals < thresholds.min_measured_frames
        || cand_pace.valid_intervals < thresholds.min_measured_frames;
    if short_series {
        reasons.push(format!(
            "short series: baseline={} frames, candidate={} frames (minimum={})",
            base_pace.valid_intervals, cand_pace.valid_intervals, thresholds.min_measured_frames
        ));
    }

    let primary_regressed = quality_regressed
        || m_frame_p99.verdict == Verdict::Regressed
        || m_stutters.verdict == Verdict::Regressed
        || m_frame_p50.verdict == Verdict::Regressed
        || m_gpu_p50.verdict == Verdict::Regressed
        || m_cpu_p50.verdict == Verdict::Regressed
        || m_memory.verdict == Verdict::Regressed
        || m_spp
            .as_ref()
            .is_some_and(|m| m.verdict == Verdict::Regressed);

    let primary_improved = m_frame_p50.verdict == Verdict::Improved
        || m_gpu_p50.verdict == Verdict::Improved
        || m_cpu_p50.verdict == Verdict::Improved
        || m_spp
            .as_ref()
            .is_some_and(|m| m.verdict == Verdict::Improved);

    let primary_inconclusive = short_series
        || m_frame_p50.verdict == Verdict::Inconclusive
        || (m_gpu_p50.baseline.is_some() && m_gpu_p50.verdict == Verdict::Inconclusive);

    let overall_verdict = if primary_regressed {
        if m_frame_p50.verdict == Verdict::Improved && m_frame_p99.verdict == Verdict::Regressed {
            reasons.push(
                "median improved while p99 regressed (tail regression blocks approval)".into(),
            );
        }
        Verdict::Regressed
    } else if primary_inconclusive {
        Verdict::Inconclusive
    } else if primary_improved {
        Verdict::Improved
    } else {
        Verdict::Stable
    };

    AbComparisonReport {
        scenario: baseline.scenario.clone(),
        baseline_build_id: baseline.build_id.clone(),
        candidate_build_id: candidate.build_id.clone(),
        baseline_hardware: baseline.hardware.clone(),
        candidate_hardware: candidate.hardware.clone(),
        overall_verdict,
        compatibility_issues: Vec::new(),
        reasons,
        metrics,
    }
}

/// Reconcile an alternating A/B and B/A pair of comparisons. If execution order
/// flips the verdict (e.g. A/B says Improved, B/A says Regressed), downgrade to
/// `Inconclusive` to prevent thermal/order bias from approving false gains.
pub fn reconcile_alternating_orders(
    ab_order: &AbComparisonReport,
    ba_order: &AbComparisonReport,
) -> Verdict {
    if ab_order.overall_verdict == Verdict::Incompatible
        || ba_order.overall_verdict == Verdict::Incompatible
    {
        return Verdict::Incompatible;
    }
    if ab_order.overall_verdict == Verdict::Regressed
        && ba_order.overall_verdict == Verdict::Regressed
    {
        return Verdict::Regressed;
    }
    if ab_order.overall_verdict == Verdict::Improved
        && ba_order.overall_verdict == Verdict::Improved
    {
        return Verdict::Improved;
    }
    if ab_order.overall_verdict == Verdict::Stable && ba_order.overall_verdict == Verdict::Stable {
        return Verdict::Stable;
    }
    Verdict::Inconclusive
}

#[cfg(test)]
mod tests {
    use super::*;
    use perfkit_protocol::{
        FramePhase, FrameRecord, MemoryRecord, PERFKIT_SCHEMA_VERSION, SeriesRecord,
        VisualQualityRecord,
    };
    use std::collections::BTreeMap;

    fn make_session(
        build: &str,
        hw: &str,
        frame_ns: &[u64],
        gpu_ns: u64,
        cpu_ns: u64,
        quality: Option<VisualQualityRecord>,
        spp: Option<u64>,
    ) -> SessionDocument {
        let mut frames = Vec::with_capacity(frame_ns.len() + 1);
        frames.push(FrameRecord {
            frame_index: 0,
            measured: false,
            phase: FramePhase::Warmup,
            interval_ns: None,
            cpu_ns: Some(cpu_ns),
            gpu_ns: Some(gpu_ns),
            wait_ns: Some(1_000_000),
            present_ns: Some(10_000),
            pass_ns: None,
            clock_domain: None,
        });
        for (i, &dt) in frame_ns.iter().enumerate() {
            frames.push(FrameRecord {
                frame_index: (i + 1) as u32,
                measured: true,
                phase: FramePhase::Measured,
                interval_ns: Some(dt),
                cpu_ns: Some(cpu_ns),
                gpu_ns: Some(gpu_ns),
                wait_ns: Some(dt.saturating_sub(cpu_ns)),
                present_ns: Some(10_000),
                pass_ns: None,
                clock_domain: None,
            });
        }
        let mut counters = BTreeMap::new();
        if let Some(v) = spp {
            counters.insert("samples_per_pixel".into(), v);
        }
        let s0 = SeriesRecord {
            repetition: 0,
            mode: "default".into(),
            create_ns: Some(10_000_000),
            passes: Vec::new(),
            memory: MemoryRecord {
                current_bytes: Some(100 << 20),
                peak_bytes: Some(110 << 20),
                allocations: Some(10),
                ..MemoryRecord::default()
            },
            counters: counters.clone(),
            frames: frames.clone(),
            quality: quality.clone(),
        };
        let s1 = SeriesRecord {
            repetition: 1,
            create_ns: Some(3_000_000),
            ..s0.clone()
        };
        SessionDocument {
            schema_version: PERFKIT_SCHEMA_VERSION.into(),
            synthetic: true,
            session_id: format!("sess-{build}"),
            build_id: build.into(),
            commit_sha: Some(build.into()),
            sdk_sha: None,
            vulkan_sha: None,
            firmware: Some("13.60".into()),
            hardware: hw.into(),
            hardware_confirmed: true,
            driver: "0x6802000".into(),
            clock_source: "simulated".into(),
            clock_frequency_hz: Some(1_000_000_000),
            clock_domain: "simulated_ns".into(),
            resolution: [3840, 2160],
            render_scale: Some(1.0),
            graphics_settings: BTreeMap::new(),
            scenario: "orbitalstation.balanced".into(),
            load: "balanced".into(),
            seed: Some(0),
            warmup_frames: 1,
            measured_frames: frame_ns.len() as u32,
            repeats: 2,
            instrumentation_mode: "LIGHT".into(),
            instrumentation_overhead_ns: None,
            dropped_events: 0,
            complete: true,
            omitted_reason: None,
            failure_reason: None,
            source_schema: None,
            source_sha256: None,
            series: vec![s0, s1],
            events: Vec::new(),
        }
    }

    #[test]
    fn same_machine_improvement_and_cross_hardware_incompatibility() {
        let base_frames = vec![16_666_667; 150];
        let fast_frames = vec![14_000_000; 150];
        let base = make_session(
            "buildA",
            "PS5 fat (RADV NAVI21)",
            &base_frames,
            8_000_000,
            1_000_000,
            None,
            None,
        );
        let cand = make_session(
            "buildB",
            "PS5 fat (RADV NAVI21)",
            &fast_frames,
            6_000_000,
            900_000,
            None,
            None,
        );
        let rep = compare_sessions(&base, &cand, ComparisonThresholds::default());
        assert_eq!(rep.overall_verdict, Verdict::Improved);

        // PS5 Fat vs PC llvmpipe MUST be Incompatible.
        let pc = make_session(
            "buildPC",
            "llvmpipe (LLVM 19.1.7)",
            &fast_frames,
            6_000_000,
            900_000,
            None,
            None,
        );
        let cross = compare_sessions(&base, &pc, ComparisonThresholds::default());
        assert_eq!(cross.overall_verdict, Verdict::Incompatible);
    }

    #[test]
    fn median_improvement_with_p99_regression_is_regressed() {
        let base_frames = vec![16_666_667; 150];
        let mut cand_frames = vec![14_000_000; 150];
        // Make slowest 5 frames spike to 25 ms -> p99 regresses badly despite faster p50!
        for slot in cand_frames.iter_mut().take(5) {
            *slot = 25_000_000;
        }
        let base = make_session(
            "buildA",
            "PS5 fat",
            &base_frames,
            8_000_000,
            1_000_000,
            None,
            None,
        );
        let cand = make_session(
            "buildB",
            "PS5 fat",
            &cand_frames,
            7_000_000,
            1_000_000,
            None,
            None,
        );
        let rep = compare_sessions(&base, &cand, ComparisonThresholds::default());
        assert_eq!(rep.overall_verdict, Verdict::Regressed);
        assert!(rep.reasons.iter().any(|r| r.contains("p99 regressed")));
    }

    #[test]
    fn handles_zero_denominator_quality_divergence_short_series_and_64_spp() {
        // Zero in denominator (cpu_ns == 0) must not produce NaN or panic.
        let frames = vec![16_666_667; 150];
        let base_zero = make_session("z0", "PS5 fat", &frames, 5_000_000, 0, None, Some(64));
        let cand_fast_spp = make_session(
            "z1",
            "PS5 fat",
            &[14_000_000; 150],
            4_000_000,
            0,
            None,
            Some(64),
        );
        let rep = compare_sessions(&base_zero, &cand_fast_spp, ComparisonThresholds::default());
        let cpu = rep.metrics.iter().find(|m| m.name == "cpu_p50_ns").unwrap();
        assert_eq!(cpu.rel_delta_pct, None);
        let spp = rep
            .metrics
            .iter()
            .find(|m| m.name == "time_to_64_spp_ns")
            .unwrap();
        assert_eq!(spp.verdict, Verdict::Improved);

        // Visual quality divergence blocks approval even when GPU is much faster.
        let bad_q = Some(VisualQualityRecord {
            mean_abs_diff: Some(3.5),
            tolerance: Some(1.0),
            passed: Some(false),
            reference_id: Some("ref.png".into()),
        });
        let cand_bad_q = make_session(
            "q1",
            "PS5 fat",
            &[12_000_000; 150],
            3_000_000,
            500_000,
            bad_q,
            None,
        );
        let rep_q = compare_sessions(&base_zero, &cand_bad_q, ComparisonThresholds::default());
        assert_eq!(rep_q.overall_verdict, Verdict::Regressed);

        // Short series (< 60 measured frames) -> Inconclusive.
        let short_a = make_session(
            "s0",
            "PS5 fat",
            &[16_666_667; 10],
            5_000_000,
            1_000_000,
            None,
            None,
        );
        let short_b = make_session(
            "s1",
            "PS5 fat",
            &[14_000_000; 10],
            4_000_000,
            1_000_000,
            None,
            None,
        );
        let rep_short = compare_sessions(&short_a, &short_b, ComparisonThresholds::default());
        assert_eq!(rep_short.overall_verdict, Verdict::Inconclusive);

        // Order bias: A/B improved vs B/A regressed -> Inconclusive.
        let mut fake_ab = rep.clone();
        fake_ab.overall_verdict = Verdict::Improved;
        let mut fake_ba = rep.clone();
        fake_ba.overall_verdict = Verdict::Regressed;
        assert_eq!(
            reconcile_alternating_orders(&fake_ab, &fake_ba),
            Verdict::Inconclusive
        );
    }
}
