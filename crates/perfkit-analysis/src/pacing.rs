// SPDX-License-Identifier: MIT OR Apache-2.0
//! Frame Pacing Analyzer (`08-PACE`).
//!
//! Formulas & statistical guards:
//! - Percentiles use nearest-rank (`ceil(N * p / 100) - 1`, 0-indexed).
//! - Minimum sample counts for tail confidence:
//!   - `p95`: `N >= 20`
//!   - `p99` & `1% Low`: `N >= 100`
//!   - `p99.9` & `0.1% Low`: `N >= 1000`
//! - `avg_fps = N * 1e9 / sum(interval_ns)` (total measured duration).
//! - `1% Low` / `0.1% Low` = `1e9 / mean(slowest k intervals)` where `k = ceil(N * q)`.
//! - Explicitly separates API return timing (`ApiReturnOnly`) from physical display presentation.

use perfkit_protocol::SessionDocument;
use serde::{Deserialize, Serialize};

pub const MIN_SAMPLES_P95: usize = 20;
pub const MIN_SAMPLES_P99: usize = 100;
pub const MIN_SAMPLES_P999: usize = 1_000;
pub const HISTOGRAM_BUCKETS: usize = 32;
pub const HISTOGRAM_BUCKET_WIDTH_NS: u64 = 2_000_000; // 2 ms per bucket

/// Supported standard target frame-rate budgets (plus custom).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FrameBudgetTarget {
    Fps30,
    Fps40,
    Fps60,
    Fps90,
    Fps120,
    Custom(u32),
}

impl FrameBudgetTarget {
    pub const fn fps(self) -> u32 {
        match self {
            Self::Fps30 => 30,
            Self::Fps40 => 40,
            Self::Fps60 => 60,
            Self::Fps90 => 90,
            Self::Fps120 => 120,
            Self::Custom(v) => v,
        }
    }

    /// Ideal frame period in nanoseconds (`floor(1e9 / fps)`).
    pub const fn budget_ns(self) -> u64 {
        let fps = self.fps();
        if fps == 0 {
            0
        } else {
            1_000_000_000 / (fps as u64)
        }
    }
}

/// Explicitly distinguishes API-level present return from physically verified scanout.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PresentationObservation {
    /// Only CPU-side `vkQueuePresentKHR` return / frame-start intervals were observed.
    /// Does NOT prove physical display scanout timing.
    ApiReturnOnly,
    /// Physical scanout / display-flip timestamps were explicitly measured.
    PhysicalDisplayObserved,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PacingConfig {
    pub target: FrameBudgetTarget,
    /// Optional display refresh rate in millihertz (e.g. `60_000`, `59_940`, `120_000`).
    pub display_refresh_mhz: Option<u32>,
    /// Tolerance margin in ns before counting a budget violation (default `1_000_000` = 1 ms).
    pub budget_tolerance_ns: u64,
    /// Stutter threshold multiplier over target budget (default `1.5`).
    pub stutter_budget_factor: f64,
    /// Stutter threshold multiplier over median frame time (default `2.0`).
    pub stutter_median_factor: f64,
    /// Adjacent frame delta threshold in ns for microstutter detection (default `2_000_000` = 2 ms).
    pub microstutter_min_delta_ns: u64,
    /// Adjacent frame delta fraction of target budget for microstutter detection (default `0.25`).
    pub microstutter_budget_fraction: f64,
    pub presentation_observation: PresentationObservation,
}

impl PacingConfig {
    pub fn for_target(target: FrameBudgetTarget) -> Self {
        Self {
            target,
            display_refresh_mhz: Some(60_000),
            budget_tolerance_ns: 1_000_000,
            stutter_budget_factor: 1.5,
            stutter_median_factor: 2.0,
            microstutter_min_delta_ns: 2_000_000,
            microstutter_budget_fraction: 0.25,
            presentation_observation: PresentationObservation::ApiReturnOnly,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CadenceAssessment {
    pub target_fps: u32,
    pub display_refresh_mhz: u32,
    pub sample_pattern: Vec<u32>,
    pub uneven_cadence: bool,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FramePacingReport {
    pub estimator: String,
    pub target_fps: u32,
    pub target_budget_ns: u64,
    pub presentation_observation: PresentationObservation,
    pub total_frames_seen: usize,
    pub valid_intervals: usize,
    pub missing_intervals: usize,
    pub avg_fps: Option<f64>,
    pub one_percent_low_fps: Option<f64>,
    pub point_one_percent_low_fps: Option<f64>,
    pub mean_ns: Option<f64>,
    pub median_ns: Option<f64>,
    pub std_dev_ns: Option<f64>,
    pub mad_ns: Option<f64>,
    pub p50_ns: Option<u64>,
    pub p90_ns: Option<u64>,
    pub p95_ns: Option<u64>,
    pub p99_ns: Option<u64>,
    pub p999_ns: Option<u64>,
    pub min_ns: Option<u64>,
    pub max_ns: Option<u64>,
    /// 32 buckets of 2 ms each; bucket 31 holds all frames `>= 62 ms`.
    pub histogram_2ms: [u32; HISTOGRAM_BUCKETS],
    pub budget_violations: usize,
    pub budget_violation_pct: Option<f64>,
    pub stutter_count: usize,
    pub worst_stutter_ns: Option<u64>,
    pub microstutter_count: usize,
    pub max_consecutive_slow_frames: usize,
    pub cadence: Option<CadenceAssessment>,
    pub warnings: Vec<String>,
}

/// Compute refresh-interval cadence pattern for `target_fps` on a `refresh_mhz` display.
pub fn assess_cadence(
    target_fps: u32,
    display_refresh_mhz: u32,
    sample_frames: u64,
) -> CadenceAssessment {
    let point = |frame: u64| -> u64 {
        if target_fps == 0 {
            return 0;
        }
        (frame * u64::from(display_refresh_mhz)).div_ceil(u64::from(target_fps) * 1000)
    };
    let pattern: Vec<u32> = (0..sample_frames)
        .map(|f| (point(f + 1).saturating_sub(point(f))) as u32)
        .collect();
    let min_v = pattern.iter().copied().min().unwrap_or(0);
    let max_v = pattern.iter().copied().max().unwrap_or(0);
    // Ignore tiny NTSC 59.94 vs 60.00 drift over 12-frame local window; flag genuine 2:1 / 3:2 pulldown.
    let uneven = min_v != max_v && sample_frames <= 12;
    let note = if uneven {
        format!(
            "{target_fps} FPS on {:.2} Hz produces uneven refresh cadence ({min_v}:{max_v} refreshes/frame)",
            f64::from(display_refresh_mhz) / 1000.0
        )
    } else {
        format!(
            "{target_fps} FPS on {:.2} Hz produces even refresh cadence ({min_v} refresh(es)/frame)",
            f64::from(display_refresh_mhz) / 1000.0
        )
    };
    CadenceAssessment {
        target_fps,
        display_refresh_mhz,
        sample_pattern: pattern,
        uneven_cadence: uneven,
        note,
    }
}

/// Nearest-rank percentile on a non-empty sorted ascending slice (`pct` in `(0.0, 100.0]`).
pub fn nearest_rank_percentile(sorted: &[u64], pct: f64) -> Option<u64> {
    if sorted.is_empty() || !(pct > 0.0 && pct <= 100.0) {
        return None;
    }
    let rank = ((sorted.len() as f64) * (pct / 100.0)).ceil() as usize;
    let idx = rank.saturating_sub(1).min(sorted.len() - 1);
    Some(sorted[idx])
}

/// Exact sample median (average of middle two elements for even length).
pub fn exact_median_f64(sorted: &[u64]) -> Option<f64> {
    let n = sorted.len();
    if n == 0 {
        return None;
    }
    if n % 2 == 1 {
        Some(sorted[n / 2] as f64)
    } else {
        Some((sorted[n / 2 - 1] as f64 + sorted[n / 2] as f64) * 0.5)
    }
}

/// Low-percentile FPS defined as inverse of the mean of the slowest `fraction` of intervals.
fn low_fps(sorted_asc: &[u64], fraction: f64) -> Option<f64> {
    let n = sorted_asc.len();
    if n == 0 {
        return None;
    }
    let k = ((n as f64) * fraction).ceil().max(1.0) as usize;
    let tail = &sorted_asc[n.saturating_sub(k)..];
    let sum: u128 = tail.iter().map(|&v| u128::from(v)).sum();
    if sum == 0 {
        return None;
    }
    let mean_ns = (sum as f64) / (tail.len() as f64);
    Some(1_000_000_000.0 / mean_ns)
}

/// Analyze a sequence of frame intervals (`None` for missing/first frame).
pub fn analyze_intervals(intervals: &[Option<u64>], config: PacingConfig) -> FramePacingReport {
    let budget_ns = config.target.budget_ns();
    let mut warnings = Vec::new();

    if config.presentation_observation == PresentationObservation::ApiReturnOnly {
        warnings.push(
            "presentation_observation=api_return_only: timings reflect frame-loop/API intervals, not physical display scanout"
                .to_string(),
        );
    }

    let valid: Vec<u64> = intervals.iter().filter_map(|&x| x).collect();
    let missing_intervals = intervals.len().saturating_sub(valid.len());
    let n = valid.len();

    let cadence = config
        .display_refresh_mhz
        .map(|hz| assess_cadence(config.target.fps(), hz, 12));
    if let Some(c) = &cadence {
        if c.uneven_cadence {
            warnings.push(c.note.clone());
        }
    }

    if n == 0 {
        warnings.push("no valid frame intervals available".to_string());
        return FramePacingReport {
            estimator: "nearest-rank".into(),
            target_fps: config.target.fps(),
            target_budget_ns: budget_ns,
            presentation_observation: config.presentation_observation,
            total_frames_seen: intervals.len(),
            valid_intervals: 0,
            missing_intervals,
            avg_fps: None,
            one_percent_low_fps: None,
            point_one_percent_low_fps: None,
            mean_ns: None,
            median_ns: None,
            std_dev_ns: None,
            mad_ns: None,
            p50_ns: None,
            p90_ns: None,
            p95_ns: None,
            p99_ns: None,
            p999_ns: None,
            min_ns: None,
            max_ns: None,
            histogram_2ms: [0; HISTOGRAM_BUCKETS],
            budget_violations: 0,
            budget_violation_pct: None,
            stutter_count: 0,
            worst_stutter_ns: None,
            microstutter_count: 0,
            max_consecutive_slow_frames: 0,
            cadence,
            warnings,
        };
    }

    let mut sorted = valid.clone();
    sorted.sort_unstable();

    let total_ns: u128 = valid.iter().map(|&v| u128::from(v)).sum();
    let mean_ns = (total_ns as f64) / (n as f64);
    let avg_fps = if total_ns > 0 {
        Some((n as f64) * 1_000_000_000.0 / (total_ns as f64))
    } else {
        None
    };

    let median_ns = exact_median_f64(&sorted);
    let std_dev_ns = if n >= 2 {
        let var: f64 = valid
            .iter()
            .map(|&v| {
                let d = (v as f64) - mean_ns;
                d * d
            })
            .sum::<f64>()
            / ((n - 1) as f64);
        Some(var.sqrt())
    } else {
        None
    };

    let mad_ns = median_ns.map(|med| {
        let mut devs: Vec<f64> = valid.iter().map(|&v| ((v as f64) - med).abs()).collect();
        devs.sort_by(|a, b| a.total_cmp(b));
        let m = devs.len();
        if m % 2 == 1 {
            devs[m / 2]
        } else {
            (devs[m / 2 - 1] + devs[m / 2]) * 0.5
        }
    });

    let p50_ns = nearest_rank_percentile(&sorted, 50.0);
    let p90_ns = nearest_rank_percentile(&sorted, 90.0);

    let p95_ns = if n >= MIN_SAMPLES_P95 {
        nearest_rank_percentile(&sorted, 95.0)
    } else {
        warnings.push(format!(
            "insufficient samples for p95 (have {n}, require >= {MIN_SAMPLES_P95})"
        ));
        None
    };

    let (p99_ns, one_percent_low_fps) = if n >= MIN_SAMPLES_P99 {
        (
            nearest_rank_percentile(&sorted, 99.0),
            low_fps(&sorted, 0.01),
        )
    } else {
        warnings.push(format!(
            "insufficient samples for p99 and 1% low (have {n}, require >= {MIN_SAMPLES_P99})"
        ));
        (None, None)
    };

    let (p999_ns, point_one_percent_low_fps) = if n >= MIN_SAMPLES_P999 {
        (
            nearest_rank_percentile(&sorted, 99.9),
            low_fps(&sorted, 0.001),
        )
    } else {
        warnings.push(format!(
            "insufficient samples for p99.9 and 0.1% low (have {n}, require >= {MIN_SAMPLES_P999})"
        ));
        (None, None)
    };

    let mut histogram_2ms = [0u32; HISTOGRAM_BUCKETS];
    let violation_limit = budget_ns.saturating_add(config.budget_tolerance_ns);
    let stutter_limit = ((budget_ns as f64) * config.stutter_budget_factor)
        .max(median_ns.unwrap_or(budget_ns as f64) * config.stutter_median_factor);
    let micro_limit = (config.microstutter_min_delta_ns as f64)
        .max((budget_ns as f64) * config.microstutter_budget_fraction);

    let mut budget_violations = 0usize;
    let mut stutter_count = 0usize;
    let mut worst_stutter_ns: Option<u64> = None;
    let mut microstutter_count = 0usize;
    let mut max_consecutive_slow_frames = 0usize;
    let mut current_slow_streak = 0usize;
    let mut prev_valid: Option<u64> = None;

    for &entry in intervals {
        let Some(dt) = entry else {
            // Missing frame boundary resets streak and adjacent-delta comparison.
            current_slow_streak = 0;
            prev_valid = None;
            continue;
        };
        let bucket = ((dt / HISTOGRAM_BUCKET_WIDTH_NS) as usize).min(HISTOGRAM_BUCKETS - 1);
        histogram_2ms[bucket] += 1;

        if dt > violation_limit {
            budget_violations += 1;
            current_slow_streak += 1;
            if current_slow_streak > max_consecutive_slow_frames {
                max_consecutive_slow_frames = current_slow_streak;
            }
        } else {
            current_slow_streak = 0;
        }

        if (dt as f64) > stutter_limit {
            stutter_count += 1;
            worst_stutter_ns = Some(worst_stutter_ns.map_or(dt, |w| w.max(dt)));
        }

        if let Some(prev) = prev_valid {
            let delta = dt.abs_diff(prev) as f64;
            if delta > micro_limit {
                microstutter_count += 1;
            }
        }
        prev_valid = Some(dt);
    }

    FramePacingReport {
        estimator: "nearest-rank".into(),
        target_fps: config.target.fps(),
        target_budget_ns: budget_ns,
        presentation_observation: config.presentation_observation,
        total_frames_seen: intervals.len(),
        valid_intervals: n,
        missing_intervals,
        avg_fps,
        one_percent_low_fps,
        point_one_percent_low_fps,
        mean_ns: Some(mean_ns),
        median_ns,
        std_dev_ns,
        mad_ns,
        p50_ns,
        p90_ns,
        p95_ns,
        p99_ns,
        p999_ns,
        min_ns: sorted.first().copied(),
        max_ns: sorted.last().copied(),
        histogram_2ms,
        budget_violations,
        budget_violation_pct: Some((budget_violations as f64) * 100.0 / (n as f64)),
        stutter_count,
        worst_stutter_ns,
        microstutter_count,
        max_consecutive_slow_frames,
        cadence,
        warnings,
    }
}

/// Analyze all measured frames across every series of a [`SessionDocument`],
/// inserting `None` boundaries between distinct repetitions so streaks and
/// microstutters never cross series boundaries.
pub fn analyze_session_pacing(
    session: &SessionDocument,
    config: PacingConfig,
) -> FramePacingReport {
    let mut intervals = Vec::new();
    for (s_idx, series) in session.series.iter().enumerate() {
        if s_idx > 0 {
            intervals.push(None);
        }
        for frame in &series.frames {
            if frame.measured {
                intervals.push(frame.interval_ns);
            }
        }
    }
    analyze_intervals(&intervals, config)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthetic_30_40_60_90_120_fps_pacing_and_cadence() {
        for (target, expected_fps) in [
            (FrameBudgetTarget::Fps30, 30.0),
            (FrameBudgetTarget::Fps40, 40.0),
            (FrameBudgetTarget::Fps60, 60.0),
            (FrameBudgetTarget::Fps90, 90.0),
            (FrameBudgetTarget::Fps120, 120.0),
        ] {
            let period = target.budget_ns();
            let mut frames = vec![None]; // initial missing interval!
            frames.extend(std::iter::repeat_n(Some(period), 1_200));

            let report = analyze_intervals(&frames, PacingConfig::for_target(target));
            assert_eq!(report.missing_intervals, 1);
            assert_eq!(report.valid_intervals, 1_200);
            assert!((report.avg_fps.unwrap() - expected_fps).abs() < 0.05);
            assert!((report.one_percent_low_fps.unwrap() - expected_fps).abs() < 0.05);
            assert!((report.point_one_percent_low_fps.unwrap() - expected_fps).abs() < 0.05);
            assert_eq!(report.p50_ns, Some(period));
            assert_eq!(report.p99_ns, Some(period));
            assert_eq!(report.p999_ns, Some(period));
            assert_eq!(report.mad_ns, Some(0.0));
            assert_eq!(report.budget_violations, 0);
            assert_eq!(report.stutter_count, 0);
            assert_eq!(report.microstutter_count, 0);
            assert_eq!(report.max_consecutive_slow_frames, 0);
            assert_eq!(
                report.presentation_observation,
                PresentationObservation::ApiReturnOnly
            );
        }

        // 40 FPS on 60 Hz must report uneven cadence [2, 1, 2, 1, ...].
        let c60 = assess_cadence(40, 60_000, 6);
        assert!(c60.uneven_cadence);
        assert_eq!(c60.sample_pattern, vec![2, 1, 2, 1, 2, 1]);

        // 40 FPS on 120 Hz must report even cadence [3, 3, ...].
        let c120 = assess_cadence(40, 120_000, 6);
        assert!(!c120.uneven_cadence);
        assert_eq!(c120.sample_pattern, vec![3, 3, 3, 3, 3, 3]);
    }

    #[test]
    fn detects_isolated_spike_microstutter_and_short_series_tail_guards() {
        let mut frames = vec![None];
        for i in 0..200 {
            if i == 100 {
                frames.push(Some(45_000_000)); // 45 ms spike
            } else {
                frames.push(Some(16_666_667));
            }
        }
        let report = analyze_intervals(&frames, PacingConfig::for_target(FrameBudgetTarget::Fps60));
        assert_eq!(report.stutter_count, 1);
        assert_eq!(report.worst_stutter_ns, Some(45_000_000));
        assert_eq!(report.budget_violations, 1);
        assert_eq!(report.max_consecutive_slow_frames, 1);
        assert_eq!(report.microstutter_count, 2); // jump up into spike + jump back down
        // N = 200 -> p99 available, p99.9 unavailable with explicit warning!
        assert!(report.p99_ns.is_some());
        assert!(report.p999_ns.is_none());
        assert!(report.point_one_percent_low_fps.is_none());
        assert!(report.warnings.iter().any(|w| w.contains("p99.9")));

        // Very short series (10 frames) must omit p95, p99, p99.9.
        let short = vec![Some(16_666_667); 10];
        let short_rep =
            analyze_intervals(&short, PacingConfig::for_target(FrameBudgetTarget::Fps60));
        assert!(short_rep.p95_ns.is_none());
        assert!(short_rep.p99_ns.is_none());
        assert!(short_rep.one_percent_low_fps.is_none());
    }

    #[test]
    fn analyzes_real_ps5_54k_frame_soak_when_present() {
        let path =
            std::path::Path::new(r"C:\Dev\output\scen\ps5-15min\orbitalstation.balanced.json");
        if !path.is_file() {
            return;
        }
        let imported = perfkit_benchmark::import_file(path, Some("ps5_15min"), None).unwrap();
        let report = analyze_session_pacing(
            &imported.session,
            PacingConfig {
                display_refresh_mhz: Some(59_940),
                ..PacingConfig::for_target(FrameBudgetTarget::Fps60)
            },
        );
        assert_eq!(report.valid_intervals, 53_999);
        assert_eq!(report.missing_intervals, 1);
        assert!(report.p999_ns.is_some());
        assert!(report.point_one_percent_low_fps.is_some());
        assert!((report.avg_fps.unwrap() - 59.94).abs() < 0.2);
        assert_eq!(report.stutter_count, 0);
        assert!(report.max_ns.unwrap() < 18_500_000);
    }
}
