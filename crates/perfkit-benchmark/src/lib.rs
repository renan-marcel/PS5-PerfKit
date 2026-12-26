// SPDX-License-Identifier: MIT OR Apache-2.0
//! Clean-room importer for `ps5vk-benchmark-2` JSON + CSV benchmark outputs.
//!
//! Guarantees:
//! - Strictly read-only on source files; records raw SHA-256 digests.
//! - Validates schema, CSV row-by-row parity, frame index sequence, summary parity, and completeness.
//! - Preserves unavailable values (`interval_ns: None`, `gpu_ns: None`, `firmware: None`) as `None`.
//! - Never overwrites collisions across multiple builds/runs for the same device and scenario.
//! - Reversible conversion between `ps5vk-benchmark-2` and `perfkit-session-1`.

use perfkit_protocol::{
    FramePhase, FrameRecord, MemoryRecord, PERFKIT_SCHEMA_VERSION, PassDescriptor, SeriesRecord,
    SessionDocument, validate_session,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

pub const VULKAN_BENCHMARK_SCHEMA: &str = "ps5vk-benchmark-2";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportError {
    Io {
        path: PathBuf,
        detail: String,
    },
    InvalidJson {
        path: PathBuf,
        detail: String,
    },
    UnsupportedSchema {
        path: PathBuf,
        found: String,
    },
    MissingCsv {
        path: PathBuf,
    },
    CsvMismatch {
        path: PathBuf,
        detail: String,
    },
    FrameSequenceInvalid {
        path: PathBuf,
        series: u32,
    },
    SummaryMismatch {
        path: PathBuf,
        series: u32,
        metric: String,
    },
    CompletenessMismatch {
        path: PathBuf,
        complete: bool,
        series: usize,
        repeats: u32,
    },
    ProtocolValidation {
        path: PathBuf,
        detail: String,
    },
}

impl fmt::Display for ImportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, detail } => write!(f, "{}: I/O error: {detail}", path.display()),
            Self::InvalidJson { path, detail } => {
                write!(f, "{}: invalid JSON: {detail}", path.display())
            }
            Self::UnsupportedSchema { path, found } => {
                write!(f, "{}: unsupported schema '{found}'", path.display())
            }
            Self::MissingCsv { path } => write!(f, "{}: sibling CSV missing", path.display()),
            Self::CsvMismatch { path, detail } => {
                write!(f, "{}: CSV mismatch: {detail}", path.display())
            }
            Self::FrameSequenceInvalid { path, series } => {
                write!(
                    f,
                    "{}: missing or out-of-order frames in series {series}",
                    path.display()
                )
            }
            Self::SummaryMismatch {
                path,
                series,
                metric,
            } => {
                write!(
                    f,
                    "{}: summary mismatch in series {series} metric '{metric}'",
                    path.display()
                )
            }
            Self::CompletenessMismatch {
                path,
                complete,
                series,
                repeats,
            } => write!(
                f,
                "{}: complete={complete} disagrees with series={series} vs repeats={repeats}",
                path.display()
            ),
            Self::ProtocolValidation { path, detail } => {
                write!(
                    f,
                    "{}: protocol validation failed: {detail}",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for ImportError {}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VkProtocol {
    pub warmup: u32,
    pub frames: u32,
    pub repeats: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VkProgram {
    pub version: String,
    pub commit: Option<String>,
    pub layer: Option<String>,
    pub system: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VkGpu {
    pub name: String,
    pub vendor: u32,
    pub device: u32,
    pub driver: u32,
    pub vulkan: [u32; 3],
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VkConsole {
    pub model: String,
    pub firmware: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VkPassInfo {
    pub name: String,
    pub width: u32,
    pub height: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VkSummary {
    pub p50: u64,
    pub p95: u64,
    pub p99: u64,
    pub max: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VkFrameRow {
    pub frame: u32,
    pub measured: bool,
    pub interval_ns: Option<u64>,
    pub cpu_ns: u64,
    pub wait_ns: u64,
    pub present_ns: u64,
    pub gpu_ns: Option<u64>,
    pub pass_ns: Option<Vec<u64>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VkSeries {
    pub repetition: u32,
    pub mode: String,
    pub create_ns: u64,
    pub passes: Vec<VkPassInfo>,
    pub counters: BTreeMap<String, u64>,
    pub memory_bytes: u64,
    pub memory_peak_bytes: u64,
    pub memory_allocations: u32,
    pub summary: BTreeMap<String, Option<VkSummary>>,
    pub frames: Vec<VkFrameRow>,
}

/// Raw `ps5vk-benchmark-2` JSON structure preserved verbatim for reversible conversion.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VulkanBenchmarkDocument {
    pub schema: String,
    pub program: VkProgram,
    pub gpu: VkGpu,
    pub console: Option<VkConsole>,
    pub capabilities: Vec<String>,
    pub missing: Vec<String>,
    pub screen: [u32; 2],
    pub step_ns: u64,
    pub seed: u32,
    pub protocol: VkProtocol,
    pub sample: String,
    pub load: String,
    pub omitted: Option<String>,
    pub failure: Option<String>,
    pub complete: bool,
    pub series: Vec<VkSeries>,
}

/// Composite identity key that prevents overwriting different builds or sessions
/// of the same device and scenario.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RecordKey {
    pub device_id: String,
    pub scenario_full: String,
    pub build_id: String,
    pub session_id: String,
}

/// One imported benchmark record with raw provenance preserved.
#[derive(Clone, Debug)]
pub struct ImportedBenchmark {
    pub key: RecordKey,
    pub source_json_path: PathBuf,
    pub source_csv_path: Option<PathBuf>,
    pub json_sha256: String,
    pub csv_sha256: Option<String>,
    pub raw: VulkanBenchmarkDocument,
    pub session: SessionDocument,
    pub warnings: Vec<String>,
}

/// Collision-free catalog of imported benchmark sessions across folders/builds.
#[derive(Clone, Debug, Default)]
pub struct BenchmarkCatalog {
    records: Vec<ImportedBenchmark>,
    pub collisions: Vec<String>,
}

impl BenchmarkCatalog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    pub fn records(&self) -> &[ImportedBenchmark] {
        &self.records
    }

    /// Insert an imported benchmark without ever overwriting an existing record.
    /// If an identical [`RecordKey`] already exists, disambiguates `session_id`
    /// and logs the collision explicitly.
    pub fn insert(&mut self, mut item: ImportedBenchmark) {
        if self.records.iter().any(|r| r.key == item.key) {
            let mut suffix = 2usize;
            loop {
                let candidate_sid = format!("{}#dup{suffix}", item.key.session_id);
                let mut candidate_key = item.key.clone();
                candidate_key.session_id = candidate_sid.clone();
                if !self.records.iter().any(|r| r.key == candidate_key) {
                    self.collisions.push(format!(
                        "exact key collision for device='{}' scenario='{}' build='{}'; preserved as '{}'",
                        item.key.device_id,
                        item.key.scenario_full,
                        item.key.build_id,
                        candidate_sid
                    ));
                    item.key = candidate_key;
                    item.session.session_id = candidate_sid;
                    break;
                }
                suffix += 1;
            }
        }
        self.records.push(item);
    }

    /// Import every `*.json` file in a folder (read-only), optionally tagging a
    /// console hint (`fat`/`slim`/`pro`) when the source JSON had `console: null`.
    pub fn import_folder(
        &mut self,
        folder: &Path,
        session_label: Option<&str>,
        console_hint: Option<&str>,
    ) -> Result<usize, ImportError> {
        let entries = fs::read_dir(folder).map_err(|e| ImportError::Io {
            path: folder.to_path_buf(),
            detail: e.to_string(),
        })?;
        let mut paths: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|x| x.path()))
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("json"))
            .collect();
        paths.sort();

        let label = session_label.map(str::to_string).unwrap_or_else(|| {
            folder
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into()
        });

        let mut count = 0usize;
        for path in paths {
            let item = import_file(&path, Some(&label), console_hint)?;
            self.insert(item);
            count += 1;
        }
        Ok(count)
    }

    /// Query all imported records matching a scenario (e.g. `"orbitalstation.balanced"`),
    /// returning every distinct build/device without collapsing them.
    pub fn by_scenario(&self, scenario_full: &str) -> Vec<&ImportedBenchmark> {
        self.records
            .iter()
            .filter(|r| r.key.scenario_full == scenario_full)
            .collect()
    }
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// Nearest-rank percentile summary matching `PS5_VulkanTemplate/rust/tools/bench.py`.
pub fn nearest_rank_summary(values: &[u64]) -> Option<VkSummary> {
    if values.is_empty() {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let rank = |pct: usize| -> u64 {
        let idx = (sorted.len() * pct).div_ceil(100) - 1;
        sorted[idx]
    };
    Some(VkSummary {
        p50: rank(50),
        p95: rank(95),
        p99: rank(99),
        max: *sorted.last().unwrap(),
    })
}

fn format_opt_u64(v: Option<u64>) -> String {
    v.map(|x| x.to_string()).unwrap_or_default()
}

fn verify_csv_parity(
    doc: &VulkanBenchmarkDocument,
    csv_path: &Path,
    csv_bytes: &[u8],
) -> Result<(), ImportError> {
    let mut rdr = csv::ReaderBuilder::new().from_reader(csv_bytes);
    let headers: Vec<String> = rdr
        .headers()
        .map_err(|e| ImportError::CsvMismatch {
            path: csv_path.to_path_buf(),
            detail: e.to_string(),
        })?
        .iter()
        .map(str::to_string)
        .collect();

    let mut rows = Vec::new();
    for rec in rdr.records() {
        let rec = rec.map_err(|e| ImportError::CsvMismatch {
            path: csv_path.to_path_buf(),
            detail: e.to_string(),
        })?;
        rows.push(rec);
    }

    let expected_rows: usize = doc.series.iter().map(|s| s.frames.len()).sum();
    if rows.len() != expected_rows {
        return Err(ImportError::CsvMismatch {
            path: csv_path.to_path_buf(),
            detail: format!("row count {} != expected {expected_rows}", rows.len()),
        });
    }

    let mut row_idx = 0usize;
    for series in &doc.series {
        for frame in &series.frames {
            let csv_row = &rows[row_idx];
            row_idx += 1;

            let mut expected_map: BTreeMap<String, String> = BTreeMap::new();
            expected_map.insert("sample".into(), doc.sample.clone());
            expected_map.insert("load".into(), doc.load.clone());
            expected_map.insert("mode".into(), series.mode.clone());
            expected_map.insert("repetition".into(), series.repetition.to_string());
            expected_map.insert("frame".into(), frame.frame.to_string());
            expected_map.insert("measured".into(), u8::from(frame.measured).to_string());
            expected_map.insert("interval_ns".into(), format_opt_u64(frame.interval_ns));
            expected_map.insert("cpu_ns".into(), frame.cpu_ns.to_string());
            expected_map.insert("wait_ns".into(), frame.wait_ns.to_string());
            expected_map.insert("present_ns".into(), frame.present_ns.to_string());
            expected_map.insert("gpu_ns".into(), format_opt_u64(frame.gpu_ns));

            if let Some(pass_ns) = &frame.pass_ns {
                if pass_ns.len() != series.passes.len() {
                    return Err(ImportError::CsvMismatch {
                        path: csv_path.to_path_buf(),
                        detail: format!(
                            "pass_ns len {} != passes len {}",
                            pass_ns.len(),
                            series.passes.len()
                        ),
                    });
                }
                for (info, &val) in series.passes.iter().zip(pass_ns.iter()) {
                    expected_map.insert(format!("pass {}_ns", info.name), val.to_string());
                }
            }

            for (col_idx, col_name) in headers.iter().enumerate() {
                let actual = csv_row.get(col_idx).unwrap_or("");
                let expected = expected_map.get(col_name).map(String::as_str).unwrap_or("");
                if actual != expected {
                    return Err(ImportError::CsvMismatch {
                        path: csv_path.to_path_buf(),
                        detail: format!(
                            "row {row_idx} col '{col_name}': actual='{actual}' != expected='{expected}'"
                        ),
                    });
                }
            }
        }
    }
    Ok(())
}

fn verify_series_integrity(doc: &VulkanBenchmarkDocument, path: &Path) -> Result<(), ImportError> {
    if doc.omitted.is_some() {
        return Ok(());
    }
    if doc.complete != (doc.series.len() == doc.protocol.repeats as usize) {
        return Err(ImportError::CompletenessMismatch {
            path: path.to_path_buf(),
            complete: doc.complete,
            series: doc.series.len(),
            repeats: doc.protocol.repeats,
        });
    }
    let expected_len = doc.protocol.warmup + doc.protocol.frames;
    for series in &doc.series {
        if series.frames.len() != expected_len as usize
            || series
                .frames
                .iter()
                .enumerate()
                .any(|(i, f)| f.frame != i as u32)
        {
            return Err(ImportError::FrameSequenceInvalid {
                path: path.to_path_buf(),
                series: series.repetition,
            });
        }

        let measured: Vec<&VkFrameRow> = series.frames.iter().filter(|f| f.measured).collect();
        let mut expected_summary: BTreeMap<String, Option<VkSummary>> = BTreeMap::new();
        expected_summary.insert(
            "frame".into(),
            nearest_rank_summary(
                &measured
                    .iter()
                    .filter_map(|f| f.interval_ns)
                    .collect::<Vec<_>>(),
            ),
        );
        expected_summary.insert(
            "CPU".into(),
            nearest_rank_summary(&measured.iter().map(|f| f.cpu_ns).collect::<Vec<_>>()),
        );
        expected_summary.insert(
            "waiting".into(),
            nearest_rank_summary(&measured.iter().map(|f| f.wait_ns).collect::<Vec<_>>()),
        );
        expected_summary.insert(
            "present".into(),
            nearest_rank_summary(&measured.iter().map(|f| f.present_ns).collect::<Vec<_>>()),
        );
        expected_summary.insert(
            "GPU".into(),
            nearest_rank_summary(&measured.iter().filter_map(|f| f.gpu_ns).collect::<Vec<_>>()),
        );
        for (idx, pass) in series.passes.iter().enumerate() {
            let vals: Vec<u64> = measured
                .iter()
                .filter_map(|f| f.pass_ns.as_ref().and_then(|p| p.get(idx).copied()))
                .collect();
            expected_summary.insert(pass.name.clone(), nearest_rank_summary(&vals));
        }

        for (k, exp) in &expected_summary {
            if series.summary.get(k) != Some(exp) {
                return Err(ImportError::SummaryMismatch {
                    path: path.to_path_buf(),
                    series: series.repetition,
                    metric: k.clone(),
                });
            }
        }
    }
    Ok(())
}

/// Convert a validated `ps5vk-benchmark-2` document into a `perfkit-session-1` [`SessionDocument`].
pub fn to_session(
    doc: &VulkanBenchmarkDocument,
    session_id: String,
    json_sha256: String,
    console_hint: Option<&str>,
) -> SessionDocument {
    let scenario_full = if doc.load.is_empty() {
        doc.sample.clone()
    } else {
        format!("{}.{}", doc.sample, doc.load)
    };
    let build_id = doc
        .program
        .commit
        .as_deref()
        .map(|s| s.chars().take(12).collect::<String>())
        .unwrap_or_else(|| format!("v{}-unknown", doc.program.version));

    let (hardware, firmware, hardware_confirmed) = if doc.program.system == "PS5" {
        if let Some(c) = &doc.console {
            (
                format!("PS5 {} ({})", c.model, doc.gpu.name),
                Some(c.firmware.clone()),
                true,
            )
        } else if let Some(hint) = console_hint {
            (format!("PS5 {hint} ({})", doc.gpu.name), None, false)
        } else {
            (format!("PS5 ({})", doc.gpu.name), None, false)
        }
    } else {
        (doc.gpu.name.clone(), None, true)
    };

    let (clock_source, clock_domain) = if doc.program.system == "PS5" {
        ("ps5_clock_gettime_monotonic", "monotonic_ns")
    } else {
        ("host_monotonic_instant", "monotonic_ns")
    };

    let mut graphics_settings = BTreeMap::new();
    graphics_settings.insert("system".into(), doc.program.system.clone());
    graphics_settings.insert("step_ns".into(), doc.step_ns.to_string());
    graphics_settings.insert(
        "vulkan_version".into(),
        format!(
            "{}.{}.{}",
            doc.gpu.vulkan[0], doc.gpu.vulkan[1], doc.gpu.vulkan[2]
        ),
    );
    if !doc.capabilities.is_empty() {
        graphics_settings.insert("capabilities".into(), doc.capabilities.join(","));
    }
    if !doc.missing.is_empty() {
        graphics_settings.insert("missing_gpu_features".into(), doc.missing.join(","));
    }

    let series = doc
        .series
        .iter()
        .map(|s| SeriesRecord {
            repetition: s.repetition,
            mode: s.mode.clone(),
            create_ns: Some(s.create_ns),
            passes: s
                .passes
                .iter()
                .map(|p| PassDescriptor {
                    name: p.name.clone(),
                    width: p.width,
                    height: p.height,
                })
                .collect(),
            memory: MemoryRecord {
                current_bytes: Some(s.memory_bytes),
                peak_bytes: Some(s.memory_peak_bytes),
                allocations: Some(s.memory_allocations),
                direct_total_bytes: None,
                direct_free_bytes: None,
                flexible_available_bytes: None,
            },
            counters: s.counters.clone(),
            frames: s
                .frames
                .iter()
                .map(|f| FrameRecord {
                    frame_index: f.frame,
                    measured: f.measured,
                    phase: if f.measured {
                        FramePhase::Measured
                    } else {
                        FramePhase::Warmup
                    },
                    interval_ns: f.interval_ns,
                    cpu_ns: Some(f.cpu_ns),
                    gpu_ns: f.gpu_ns,
                    wait_ns: Some(f.wait_ns),
                    present_ns: Some(f.present_ns),
                    pass_ns: f
                        .pass_ns
                        .as_ref()
                        .map(|v| v.iter().copied().map(Some).collect()),
                    clock_domain: None,
                })
                .collect(),
            quality: None,
        })
        .collect();

    SessionDocument {
        schema_version: PERFKIT_SCHEMA_VERSION.into(),
        synthetic: false,
        session_id,
        build_id,
        commit_sha: doc.program.commit.clone(),
        sdk_sha: None,
        vulkan_sha: doc.program.layer.clone(),
        firmware,
        hardware,
        hardware_confirmed,
        driver: format!("{:#x}", doc.gpu.driver),
        clock_source: clock_source.into(),
        clock_frequency_hz: Some(1_000_000_000),
        clock_domain: clock_domain.into(),
        resolution: doc.screen,
        render_scale: Some(1.0),
        graphics_settings,
        scenario: scenario_full,
        load: doc.load.clone(),
        seed: Some(doc.seed),
        warmup_frames: doc.protocol.warmup,
        measured_frames: doc.protocol.frames,
        repeats: doc.protocol.repeats,
        instrumentation_mode: "LIGHT".into(),
        instrumentation_overhead_ns: None,
        dropped_events: 0,
        complete: doc.complete,
        omitted_reason: doc.omitted.clone(),
        failure_reason: doc.failure.clone(),
        source_schema: Some(VULKAN_BENCHMARK_SCHEMA.into()),
        source_sha256: Some(json_sha256),
        series,
        events: Vec::new(),
    }
}

/// Reversible export from `SessionDocument` back to `ps5vk-benchmark-2` JSON model,
/// preserving series, frames, summaries, counters, and memory fields.
pub fn to_vulkan_benchmark(
    session: &SessionDocument,
    template: &VulkanBenchmarkDocument,
) -> VulkanBenchmarkDocument {
    let series = session
        .series
        .iter()
        .map(|s| {
            let frames: Vec<VkFrameRow> = s
                .frames
                .iter()
                .map(|f| VkFrameRow {
                    frame: f.frame_index,
                    measured: f.measured,
                    interval_ns: f.interval_ns,
                    cpu_ns: f.cpu_ns.unwrap_or(0),
                    wait_ns: f.wait_ns.unwrap_or(0),
                    present_ns: f.present_ns.unwrap_or(0),
                    gpu_ns: f.gpu_ns,
                    pass_ns: f
                        .pass_ns
                        .as_ref()
                        .map(|v| v.iter().map(|x| x.unwrap_or(0)).collect()),
                })
                .collect();
            let passes: Vec<VkPassInfo> = s
                .passes
                .iter()
                .map(|p| VkPassInfo {
                    name: p.name.clone(),
                    width: p.width,
                    height: p.height,
                })
                .collect();
            let measured: Vec<&VkFrameRow> = frames.iter().filter(|f| f.measured).collect();
            let mut summary = BTreeMap::new();
            summary.insert(
                "frame".into(),
                nearest_rank_summary(
                    &measured
                        .iter()
                        .filter_map(|f| f.interval_ns)
                        .collect::<Vec<_>>(),
                ),
            );
            summary.insert(
                "CPU".into(),
                nearest_rank_summary(&measured.iter().map(|f| f.cpu_ns).collect::<Vec<_>>()),
            );
            summary.insert(
                "waiting".into(),
                nearest_rank_summary(&measured.iter().map(|f| f.wait_ns).collect::<Vec<_>>()),
            );
            summary.insert(
                "present".into(),
                nearest_rank_summary(&measured.iter().map(|f| f.present_ns).collect::<Vec<_>>()),
            );
            summary.insert(
                "GPU".into(),
                nearest_rank_summary(&measured.iter().filter_map(|f| f.gpu_ns).collect::<Vec<_>>()),
            );
            for (idx, p) in passes.iter().enumerate() {
                let vals: Vec<u64> = measured
                    .iter()
                    .filter_map(|f| f.pass_ns.as_ref().and_then(|v| v.get(idx).copied()))
                    .collect();
                summary.insert(p.name.clone(), nearest_rank_summary(&vals));
            }
            VkSeries {
                repetition: s.repetition,
                mode: s.mode.clone(),
                create_ns: s.create_ns.unwrap_or(0),
                passes,
                counters: s.counters.clone(),
                memory_bytes: s.memory.current_bytes.unwrap_or(0),
                memory_peak_bytes: s.memory.peak_bytes.unwrap_or(0),
                memory_allocations: s.memory.allocations.unwrap_or(0),
                summary,
                frames,
            }
        })
        .collect();

    VulkanBenchmarkDocument {
        schema: VULKAN_BENCHMARK_SCHEMA.into(),
        program: template.program.clone(),
        gpu: template.gpu.clone(),
        console: template.console.clone(),
        capabilities: template.capabilities.clone(),
        missing: template.missing.clone(),
        screen: session.resolution,
        step_ns: template.step_ns,
        seed: session.seed.unwrap_or(template.seed),
        protocol: VkProtocol {
            warmup: session.warmup_frames,
            frames: session.measured_frames,
            repeats: session.repeats,
        },
        sample: template.sample.clone(),
        load: session.load.clone(),
        omitted: session.omitted_reason.clone(),
        failure: session.failure_reason.clone(),
        complete: session.complete,
        series,
    }
}

/// Import a single `ps5vk-benchmark-2` JSON file and validate its sibling CSV (when not omitted).
pub fn import_file(
    json_path: &Path,
    session_label: Option<&str>,
    console_hint: Option<&str>,
) -> Result<ImportedBenchmark, ImportError> {
    let json_bytes = fs::read(json_path).map_err(|e| ImportError::Io {
        path: json_path.to_path_buf(),
        detail: e.to_string(),
    })?;
    let json_sha256 = sha256_hex(&json_bytes);

    let val: serde_json::Value =
        serde_json::from_slice(&json_bytes).map_err(|e| ImportError::InvalidJson {
            path: json_path.to_path_buf(),
            detail: e.to_string(),
        })?;
    let schema = val
        .get("schema")
        .and_then(|s| s.as_str())
        .unwrap_or("<missing>");
    if schema != VULKAN_BENCHMARK_SCHEMA {
        return Err(ImportError::UnsupportedSchema {
            path: json_path.to_path_buf(),
            found: schema.to_string(),
        });
    }

    let raw: VulkanBenchmarkDocument =
        serde_json::from_value(val).map_err(|e| ImportError::InvalidJson {
            path: json_path.to_path_buf(),
            detail: e.to_string(),
        })?;

    verify_series_integrity(&raw, json_path)?;

    let mut source_csv_path = None;
    let mut csv_sha256 = None;
    if raw.omitted.is_none() {
        let csv_path = json_path.with_extension("csv");
        if !csv_path.is_file() {
            return Err(ImportError::MissingCsv { path: csv_path });
        }
        let csv_bytes = fs::read(&csv_path).map_err(|e| ImportError::Io {
            path: csv_path.clone(),
            detail: e.to_string(),
        })?;
        verify_csv_parity(&raw, &csv_path, &csv_bytes)?;
        csv_sha256 = Some(sha256_hex(&csv_bytes));
        source_csv_path = Some(csv_path);
    }

    let prefix = session_label.unwrap_or("run");
    let session_id = format!("{prefix}:{}", &json_sha256[..12]);
    let session = to_session(&raw, session_id.clone(), json_sha256.clone(), console_hint);
    let validation = validate_session(&session).map_err(|e| ImportError::ProtocolValidation {
        path: json_path.to_path_buf(),
        detail: e.to_string(),
    })?;

    let key = RecordKey {
        device_id: session.hardware.clone(),
        scenario_full: session.scenario.clone(),
        build_id: session.build_id.clone(),
        session_id,
    };

    Ok(ImportedBenchmark {
        key,
        source_json_path: json_path.to_path_buf(),
        source_csv_path,
        json_sha256,
        csv_sha256,
        raw,
        session,
        warnings: validation.warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("perfkit_import_test_{tag}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_synthetic_benchmark(
        dir: &Path,
        name: &str,
        commit: &str,
        omitted: Option<&str>,
    ) -> PathBuf {
        let json_path = dir.join(format!("{name}.json"));
        let csv_path = dir.join(format!("{name}.csv"));
        let frames = if omitted.is_some() {
            Vec::new()
        } else {
            vec![
                VkFrameRow {
                    frame: 0,
                    measured: false,
                    interval_ns: None, // first interval MUST stay null
                    cpu_ns: 1_000_000,
                    wait_ns: 500_000,
                    present_ns: 10_000,
                    gpu_ns: Some(2_000_000),
                    pass_ns: Some(vec![1_200_000, 800_000]),
                },
                VkFrameRow {
                    frame: 1,
                    measured: true,
                    interval_ns: Some(16_666_667),
                    cpu_ns: 900_000,
                    wait_ns: 15_700_000,
                    present_ns: 9_000,
                    gpu_ns: Some(1_950_000),
                    pass_ns: Some(vec![1_150_000, 800_000]),
                },
            ]
        };

        let mut summary = BTreeMap::new();
        summary.insert("frame".into(), nearest_rank_summary(&[16_666_667]));
        summary.insert("CPU".into(), nearest_rank_summary(&[900_000]));
        summary.insert("waiting".into(), nearest_rank_summary(&[15_700_000]));
        summary.insert("present".into(), nearest_rank_summary(&[9_000]));
        summary.insert("GPU".into(), nearest_rank_summary(&[1_950_000]));
        summary.insert("a, over space".into(), nearest_rank_summary(&[1_150_000]));
        summary.insert("screen".into(), nearest_rank_summary(&[800_000]));

        let series = if omitted.is_some() {
            Vec::new()
        } else {
            vec![VkSeries {
                repetition: 0,
                mode: "default".into(),
                create_ns: 5_000_000,
                passes: vec![
                    VkPassInfo {
                        name: "a, over space".into(),
                        width: 1920,
                        height: 1080,
                    },
                    VkPassInfo {
                        name: "screen".into(),
                        width: 1920,
                        height: 1080,
                    },
                ],
                counters: [("draws".into(), 42)].into(),
                memory_bytes: 64 << 20,
                memory_peak_bytes: 66 << 20,
                memory_allocations: 12,
                summary,
                frames,
            }]
        };

        let doc = VulkanBenchmarkDocument {
            schema: VULKAN_BENCHMARK_SCHEMA.into(),
            program: VkProgram {
                version: "1.5.0".into(),
                commit: Some(commit.into()),
                layer: Some("675639157d5baffec6535c0076365dad257dd6f0".into()),
                system: "PS5".into(),
            },
            gpu: VkGpu {
                name: "PlayStation 5 GPU (RADV NAVI21)".into(),
                vendor: 0x1002,
                device: 0x13e9,
                driver: 0x6802000,
                vulkan: [1, 4, 354],
            },
            console: Some(VkConsole {
                model: "fat".into(),
                firmware: "13.60".into(),
            }),
            capabilities: vec!["ray queries".into()],
            missing: Vec::new(),
            screen: [3840, 2160],
            step_ns: 16_666_666,
            seed: 0,
            protocol: VkProtocol {
                warmup: 1,
                frames: 1,
                repeats: 1,
            },
            sample: name.into(),
            load: "".into(),
            omitted: omitted.map(str::to_string),
            failure: None,
            complete: omitted.is_none(),
            series,
        };

        fs::write(&json_path, serde_json::to_vec_pretty(&doc).unwrap()).unwrap();
        if omitted.is_none() {
            let csv = concat!(
                "sample,load,mode,repetition,frame,measured,interval_ns,cpu_ns,wait_ns,present_ns,gpu_ns,\"pass a, over space_ns\",pass screen_ns\n",
                "scene_x,,default,0,0,0,,1000000,500000,10000,2000000,1200000,800000\n",
                "scene_x,,default,0,1,1,16666667,900000,15700000,9000,1950000,1150000,800000\n"
            )
            .replace("scene_x", name);
            fs::write(&csv_path, csv).unwrap();
        }
        json_path
    }

    #[test]
    fn imports_two_builds_same_device_without_overwriting_and_is_reversible() {
        let d1 = temp_dir("build_a");
        let d2 = temp_dir("build_b");
        let p1 = write_synthetic_benchmark(
            &d1,
            "demo",
            "aaaa111122223333444455556666777788889999",
            None,
        );
        let _p2 = write_synthetic_benchmark(
            &d2,
            "demo",
            "bbbb111122223333444455556666777788889999",
            None,
        );
        let original_bytes = fs::read(&p1).unwrap();

        let mut catalog = BenchmarkCatalog::new();
        assert_eq!(catalog.import_folder(&d1, Some("runA"), None).unwrap(), 1);
        assert_eq!(catalog.import_folder(&d2, Some("runB"), None).unwrap(), 1);

        let rows = catalog.by_scenario("demo");
        assert_eq!(
            rows.len(),
            2,
            "must preserve both builds without collision overwrite"
        );
        assert_ne!(rows[0].key.build_id, rows[1].key.build_id);
        assert_eq!(rows[0].session.series[0].frames[0].interval_ns, None);

        // Reversible conversion preserves full document without touching input file.
        let back = to_vulkan_benchmark(&rows[0].session, &rows[0].raw);
        assert_eq!(back, rows[0].raw);
        assert_eq!(fs::read(&p1).unwrap(), original_bytes);

        // Re-importing the exact same file never overwrites; disambiguates & logs collision.
        let dup = import_file(&p1, Some("runA"), None).unwrap();
        catalog.insert(dup);
        assert_eq!(catalog.by_scenario("demo").len(), 3);
        assert_eq!(catalog.collisions.len(), 1);

        let _ = fs::remove_dir_all(&d1);
        let _ = fs::remove_dir_all(&d2);
    }

    #[test]
    fn handles_omitted_and_rejects_divergent_csv_and_unknown_schema() {
        let dir = temp_dir("neg");
        let omitted_path = write_synthetic_benchmark(
            &dir,
            "no_rt",
            "cccc111122223333444455556666777788889999",
            Some("missing ray query"),
        );
        let imported = import_file(&omitted_path, Some("omit"), None).unwrap();
        assert_eq!(
            imported.session.omitted_reason.as_deref(),
            Some("missing ray query")
        );
        assert!(imported.source_csv_path.is_none());

        // Divergent CSV must fail.
        let bad_csv = write_synthetic_benchmark(
            &dir,
            "divergent",
            "dddd111122223333444455556666777788889999",
            None,
        );
        let csv_path = bad_csv.with_extension("csv");
        let tampered = fs::read_to_string(&csv_path)
            .unwrap()
            .replace("16666667", "99999999");
        fs::write(&csv_path, tampered).unwrap();
        assert!(matches!(
            import_file(&bad_csv, Some("bad"), None),
            Err(ImportError::CsvMismatch { .. })
        ));

        // Unknown schema must fail.
        let bad_schema = dir.join("unknown.json");
        fs::write(&bad_schema, r#"{"schema":"ps5vk-benchmark-99"}"#).unwrap();
        assert!(matches!(
            import_file(&bad_schema, Some("bad"), None),
            Err(ImportError::UnsupportedSchema { .. })
        ));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn imports_all_147_real_datasets_when_present() {
        let datasets = [
            (r"C:\Dev\output\scen\ps5", "ps5_67", Some("fat")),
            (r"C:\Dev\output\scen\ps5-15min", "ps5_15min", None),
            (r"C:\Dev\output\scen\ps5-reopen", "ps5_reopen", None),
            (r"C:\Dev\output\scen\short\benchmarks", "pc_short_67", None),
            (
                r"C:\Dev\output\scen\reopen\benchmarks",
                "pc_reopen_10",
                None,
            ),
            (r"C:\Dev\output\bg\tpl-host\benchmarks", "pc_host_1", None),
        ];
        if !Path::new(datasets[0].0).is_dir() {
            return;
        }
        let mut catalog = BenchmarkCatalog::new();
        for (folder, label, hint) in datasets {
            catalog
                .import_folder(Path::new(folder), Some(label), hint)
                .unwrap_or_else(|e| panic!("failed importing {folder}: {e}"));
        }
        assert_eq!(catalog.len(), 147);
        assert!(catalog.collisions.is_empty());

        // Same hardware (PS5 Fat) + same scenario + two distinct commits preserved side by side!
        let balanced_ps5: Vec<_> = catalog
            .by_scenario("orbitalstation.balanced")
            .into_iter()
            .filter(|r| r.key.device_id.starts_with("PS5"))
            .collect();
        assert_eq!(balanced_ps5.len(), 2);
        assert_ne!(balanced_ps5[0].key.build_id, balanced_ps5[1].key.build_id);

        // Same hardware (PS5 Fat) + same scenario + two distinct commits preserved side by side!
        let extreme_ps5: Vec<_> = catalog
            .by_scenario("orbitalstation.extreme")
            .into_iter()
            .filter(|r| r.key.device_id.starts_with("PS5"))
            .collect();
        assert_eq!(extreme_ps5.len(), 2);
        assert_ne!(extreme_ps5[0].key.build_id, extreme_ps5[1].key.build_id);
    }
}
