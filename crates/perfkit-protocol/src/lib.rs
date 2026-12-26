// SPDX-License-Identifier: MIT OR Apache-2.0
//! Versioned data contract for PS5-PerfKit (`perfkit-session-1`).
//!
//! Guarantees:
//! - Timings in nanoseconds (`u64`), memory in bytes (`u64`).
//! - Unavailable values are ALWAYS `Option::None` (`null` in JSON), never `0`.
//! - Explicit clock source, frequency, and domain; uncorrelated clocks cannot be subtracted.
//! - Forward-compatible unknown event variants preserved lossless across round-trip.
//! - Bounded size limits against malformed/overflowing captures.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

pub const PERFKIT_SCHEMA_VERSION: &str = "perfkit-session-1";
pub const MAX_JSON_BYTES: usize = 64 * 1024 * 1024;
pub const MAX_SERIES: usize = 1024;
pub const MAX_FRAMES_PER_SERIES: usize = 200_000;
pub const MAX_EVENTS: usize = 1_000_000;
pub const MAX_PASSES: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProtocolError {
    PayloadTooLarge {
        bytes: usize,
        max: usize,
    },
    InvalidJson(String),
    UnsupportedSchema(String),
    MissingRequiredField(&'static str),
    LimitExceeded {
        field: &'static str,
        actual: usize,
        max: usize,
    },
    Overflow(&'static str),
    InvalidValue {
        field: &'static str,
        detail: String,
    },
    UncorrelatedClockDomains {
        left: String,
        right: String,
    },
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PayloadTooLarge { bytes, max } => {
                write!(f, "payload size {bytes} exceeds limit {max}")
            }
            Self::InvalidJson(msg) => write!(f, "invalid JSON: {msg}"),
            Self::UnsupportedSchema(s) => write!(f, "unsupported schema version: {s}"),
            Self::MissingRequiredField(field) => write!(f, "missing required field: {field}"),
            Self::LimitExceeded { field, actual, max } => {
                write!(f, "limit exceeded for {field}: {actual} > {max}")
            }
            Self::Overflow(what) => write!(f, "arithmetic overflow in {what}"),
            Self::InvalidValue { field, detail } => {
                write!(f, "invalid value for {field}: {detail}")
            }
            Self::UncorrelatedClockDomains { left, right } => {
                write!(
                    f,
                    "cannot subtract across uncorrelated clock domains: {left} vs {right}"
                )
            }
        }
    }
}

impl std::error::Error for ProtocolError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FramePhase {
    Warmup,
    Measured,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PassDescriptor {
    pub name: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MemoryRecord {
    pub current_bytes: Option<u64>,
    pub peak_bytes: Option<u64>,
    pub allocations: Option<u32>,
    pub direct_total_bytes: Option<u64>,
    pub direct_free_bytes: Option<u64>,
    pub flexible_available_bytes: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VisualQualityRecord {
    /// Mean absolute pixel difference (0..255) against reference image, if measured.
    pub mean_abs_diff: Option<f64>,
    /// Maximum tolerated mean absolute difference.
    pub tolerance: Option<f64>,
    /// Whether visual comparison passed.
    pub passed: Option<bool>,
    /// Reference image identifier/hash.
    pub reference_id: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FrameRecord {
    pub frame_index: u32,
    pub measured: bool,
    pub phase: FramePhase,
    /// Interval since start of previous frame in ns (`None` for first frame or unavailable).
    pub interval_ns: Option<u64>,
    pub cpu_ns: Option<u64>,
    pub gpu_ns: Option<u64>,
    pub wait_ns: Option<u64>,
    pub present_ns: Option<u64>,
    /// Per-pass GPU timings in ns (matching `SeriesRecord::passes`), `None` if unavailable.
    pub pass_ns: Option<Vec<Option<u64>>>,
    /// Optional per-frame clock domain override when different from session default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clock_domain: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SeriesRecord {
    pub repetition: u32,
    pub mode: String,
    /// First/subsequent creation & pipeline compilation time in ns.
    pub create_ns: Option<u64>,
    pub passes: Vec<PassDescriptor>,
    pub memory: MemoryRecord,
    pub counters: BTreeMap<String, u64>,
    pub frames: Vec<FrameRecord>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality: Option<VisualQualityRecord>,
}

/// Forward-compatible trace event record. Unknown `kind` values are preserved verbatim.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TraceEventRecord {
    pub kind: String,
    pub timestamp_ns: Option<u64>,
    pub duration_ns: Option<u64>,
    pub thread_id: Option<u32>,
    pub frame_index: Option<u32>,
    pub clock_domain: String,
    #[serde(default)]
    pub attributes: BTreeMap<String, serde_json::Value>,
}

/// Top-level versioned session document (`perfkit-session-1`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SessionDocument {
    pub schema_version: String,
    /// Explicit synthetic marker; synthetic fixtures validate tools, never hardware performance.
    #[serde(default)]
    pub synthetic: bool,
    pub session_id: String,
    pub build_id: String,
    pub commit_sha: Option<String>,
    pub sdk_sha: Option<String>,
    pub vulkan_sha: Option<String>,
    pub firmware: Option<String>,
    pub hardware: String,
    pub hardware_confirmed: bool,
    pub driver: String,
    pub clock_source: String,
    pub clock_frequency_hz: Option<u64>,
    pub clock_domain: String,
    pub resolution: [u32; 2],
    pub render_scale: Option<f32>,
    #[serde(default)]
    pub graphics_settings: BTreeMap<String, String>,
    pub scenario: String,
    #[serde(default)]
    pub load: String,
    pub seed: Option<u32>,
    pub warmup_frames: u32,
    pub measured_frames: u32,
    pub repeats: u32,
    pub instrumentation_mode: String,
    pub instrumentation_overhead_ns: Option<u64>,
    pub dropped_events: u64,
    pub complete: bool,
    pub omitted_reason: Option<String>,
    pub failure_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_schema: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_sha256: Option<String>,
    #[serde(default)]
    pub series: Vec<SeriesRecord>,
    #[serde(default)]
    pub events: Vec<TraceEventRecord>,
}

/// Non-fatal integrity warnings (e.g. partial capture, unknown events, missing firmware).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidationReport {
    pub warnings: Vec<String>,
    pub unknown_event_kinds: Vec<String>,
    pub total_frames: u64,
}

const KNOWN_EVENT_KINDS: &[&str] = &[
    "frame_begin",
    "frame_end",
    "cpu_scope",
    "gpu_pass",
    "wait",
    "present",
    "memory_snapshot",
    "pipeline_create",
    "freeze_incident",
];

/// Ensure two timestamps belong to the same clock domain before computing a difference.
pub fn checked_domain_delta(
    start_ns: Option<u64>,
    start_domain: &str,
    end_ns: Option<u64>,
    end_domain: &str,
) -> Result<Option<u64>, ProtocolError> {
    if start_domain != end_domain {
        return Err(ProtocolError::UncorrelatedClockDomains {
            left: start_domain.to_string(),
            right: end_domain.to_string(),
        });
    }
    match (start_ns, end_ns) {
        (Some(s), Some(e)) => Ok(e.checked_sub(s)),
        _ => Ok(None),
    }
}

/// Parse and migrate (when supported) a JSON byte slice into a validated [`SessionDocument`].
pub fn parse_and_validate(
    bytes: &[u8],
) -> Result<(SessionDocument, ValidationReport), ProtocolError> {
    if bytes.len() > MAX_JSON_BYTES {
        return Err(ProtocolError::PayloadTooLarge {
            bytes: bytes.len(),
            max: MAX_JSON_BYTES,
        });
    }
    let raw_val: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| ProtocolError::InvalidJson(e.to_string()))?;
    let schema = raw_val
        .get("schema_version")
        .and_then(|v| v.as_str())
        .ok_or(ProtocolError::MissingRequiredField("schema_version"))?;
    if schema != PERFKIT_SCHEMA_VERSION {
        return Err(ProtocolError::UnsupportedSchema(schema.to_string()));
    }
    let doc: SessionDocument =
        serde_json::from_value(raw_val).map_err(|e| ProtocolError::InvalidJson(e.to_string()))?;
    let report = validate_session(&doc)?;
    Ok((doc, report))
}

/// Validate structural invariants, bounds, overflow safety, and partial capture metadata.
pub fn validate_session(doc: &SessionDocument) -> Result<ValidationReport, ProtocolError> {
    if doc.schema_version != PERFKIT_SCHEMA_VERSION {
        return Err(ProtocolError::UnsupportedSchema(doc.schema_version.clone()));
    }
    if doc.session_id.trim().is_empty() {
        return Err(ProtocolError::MissingRequiredField("session_id"));
    }
    if doc.build_id.trim().is_empty() {
        return Err(ProtocolError::MissingRequiredField("build_id"));
    }
    if doc.hardware.trim().is_empty() {
        return Err(ProtocolError::MissingRequiredField("hardware"));
    }
    if doc.scenario.trim().is_empty() {
        return Err(ProtocolError::MissingRequiredField("scenario"));
    }
    if doc.clock_source.trim().is_empty() {
        return Err(ProtocolError::MissingRequiredField("clock_source"));
    }
    if doc.clock_domain.trim().is_empty() {
        return Err(ProtocolError::MissingRequiredField("clock_domain"));
    }
    if let Some(scale) = doc.render_scale {
        if !scale.is_finite() || scale <= 0.0 || scale > 4.0 {
            return Err(ProtocolError::InvalidValue {
                field: "render_scale",
                detail: format!("{scale}"),
            });
        }
    }
    if let Some(freq) = doc.clock_frequency_hz {
        if freq == 0 {
            return Err(ProtocolError::InvalidValue {
                field: "clock_frequency_hz",
                detail: "must be > 0 or null".to_string(),
            });
        }
    }
    if doc.series.len() > MAX_SERIES {
        return Err(ProtocolError::LimitExceeded {
            field: "series",
            actual: doc.series.len(),
            max: MAX_SERIES,
        });
    }
    if doc.events.len() > MAX_EVENTS {
        return Err(ProtocolError::LimitExceeded {
            field: "events",
            actual: doc.events.len(),
            max: MAX_EVENTS,
        });
    }

    // Overflow check for expected protocol total frames.
    let expected_per_series = u64::from(doc.warmup_frames)
        .checked_add(u64::from(doc.measured_frames))
        .ok_or(ProtocolError::Overflow("warmup_frames + measured_frames"))?;
    let _expected_total = expected_per_series
        .checked_mul(u64::from(doc.repeats))
        .ok_or(ProtocolError::Overflow("frames * repeats"))?;

    let mut warnings = Vec::new();
    let mut total_frames = 0u64;

    if !doc.complete {
        warnings.push("partial capture: complete=false".to_string());
    }
    if doc.dropped_events > 0 {
        warnings.push(format!("capture dropped {} event(s)", doc.dropped_events));
    }
    if !doc.hardware_confirmed {
        warnings.push("hardware_confirmed=false".to_string());
    }
    if doc.firmware.is_none() {
        warnings.push("firmware unavailable".to_string());
    }

    for s in &doc.series {
        if s.passes.len() > MAX_PASSES {
            return Err(ProtocolError::LimitExceeded {
                field: "passes",
                actual: s.passes.len(),
                max: MAX_PASSES,
            });
        }
        if s.frames.len() > MAX_FRAMES_PER_SERIES {
            return Err(ProtocolError::LimitExceeded {
                field: "frames",
                actual: s.frames.len(),
                max: MAX_FRAMES_PER_SERIES,
            });
        }
        for frame in &s.frames {
            if let Some(pass_times) = &frame.pass_ns {
                if pass_times.len() != s.passes.len() {
                    return Err(ProtocolError::InvalidValue {
                        field: "pass_ns",
                        detail: format!(
                            "len {} != passes len {} at rep {} frame {}",
                            pass_times.len(),
                            s.passes.len(),
                            s.repetition,
                            frame.frame_index
                        ),
                    });
                }
            }
            if frame.measured != (frame.phase == FramePhase::Measured) {
                return Err(ProtocolError::InvalidValue {
                    field: "phase",
                    detail: format!(
                        "measured={} conflicts with phase={:?} at rep {} frame {}",
                        frame.measured, frame.phase, s.repetition, frame.frame_index
                    ),
                });
            }
        }
        total_frames = total_frames
            .checked_add(s.frames.len() as u64)
            .ok_or(ProtocolError::Overflow("total_frames"))?;
    }

    let mut unknown_event_kinds = Vec::new();
    for ev in &doc.events {
        if !KNOWN_EVENT_KINDS.contains(&ev.kind.as_str()) && !unknown_event_kinds.contains(&ev.kind)
        {
            unknown_event_kinds.push(ev.kind.clone());
        }
        if ev.clock_domain != doc.clock_domain {
            warnings.push(format!(
                "event '{}' uses clock_domain '{}' (session default '{}')",
                ev.kind, ev.clock_domain, doc.clock_domain
            ));
        }
    }

    Ok(ValidationReport {
        warnings,
        unknown_event_kinds,
        total_frames,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn load_fixture(name: &str) -> Vec<u8> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../fixtures/synthetic")
            .join(name);
        std::fs::read(&path).unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()))
    }

    #[test]
    fn roundtrip_valid_synthetic_fixture() {
        let raw = load_fixture("valid_session_v1.json");
        let (doc, report) = parse_and_validate(&raw).unwrap();
        assert!(doc.synthetic);
        assert_eq!(doc.schema_version, PERFKIT_SCHEMA_VERSION);
        assert_eq!(report.total_frames, 3);
        // Unavailable first frame interval stays None, never 0.
        assert_eq!(doc.series[0].frames[0].interval_ns, None);
        assert_eq!(doc.series[0].frames[1].gpu_ns, None);

        let serialized = serde_json::to_vec(&doc).unwrap();
        let (back, _) = parse_and_validate(&serialized).unwrap();
        assert_eq!(back, doc);
    }

    #[test]
    fn partial_capture_and_unknown_events_are_preserved() {
        let raw = load_fixture("partial_capture_v1.json");
        let (doc, report) = parse_and_validate(&raw).unwrap();
        assert!(doc.synthetic);
        assert!(!doc.complete);
        assert!(
            report
                .warnings
                .iter()
                .any(|w| w.contains("partial capture"))
        );
        assert_eq!(report.unknown_event_kinds, vec!["future_vendor_marker"]);

        let round = serde_json::to_vec(&doc).unwrap();
        let (back, _) = parse_and_validate(&round).unwrap();
        assert_eq!(back.events[0].kind, "future_vendor_marker");
    }

    #[test]
    fn rejects_unknown_schema_missing_fields_overflow_and_uncorrelated_clocks() {
        let bad = load_fixture("invalid_schema.json");
        assert!(matches!(
            parse_and_validate(&bad),
            Err(ProtocolError::UnsupportedSchema(_))
        ));

        // Overflow check on protocol frame count.
        let raw = load_fixture("valid_session_v1.json");
        let (mut doc, _) = parse_and_validate(&raw).unwrap();
        doc.warmup_frames = u32::MAX;
        doc.measured_frames = u32::MAX;
        doc.repeats = u32::MAX;
        assert!(matches!(
            validate_session(&doc),
            Err(ProtocolError::Overflow(_))
        ));

        // Missing required field.
        let (mut doc2, _) = parse_and_validate(&raw).unwrap();
        doc2.session_id.clear();
        assert!(matches!(
            validate_session(&doc2),
            Err(ProtocolError::MissingRequiredField("session_id"))
        ));

        // Uncorrelated clock domain subtraction must fail.
        let err = checked_domain_delta(Some(100), "monotonic_ns", Some(200), "gpu_ticks");
        assert!(matches!(
            err,
            Err(ProtocolError::UncorrelatedClockDomains { .. })
        ));
        assert_eq!(
            checked_domain_delta(Some(100), "monotonic_ns", Some(250), "monotonic_ns").unwrap(),
            Some(150)
        );
        assert_eq!(
            checked_domain_delta(Some(250), "monotonic_ns", Some(100), "monotonic_ns").unwrap(),
            None
        );
    }
}
