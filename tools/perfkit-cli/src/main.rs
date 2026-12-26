// SPDX-License-Identifier: MIT OR Apache-2.0
//! Unified host CLI for PS5-PerfKit (`12-TOOLS`).
//!
//! Exit codes:
//! - `0`: success (or A/B verdict `IMPROVED` / `STABLE`)
//! - `1`: usage / argument / I/O error
//! - `2`: schema / integrity validation failure
//! - `3`: A/B verdict `REGRESSED`
//! - `4`: A/B verdict `INCONCLUSIVE` or `INCOMPATIBLE`

mod export;

use export::{
    export_comparison_html, export_perfetto_json, export_session_csv, export_session_html,
};
use perfkit_analysis::ab::{ComparisonThresholds, Verdict, compare_sessions};
use perfkit_analysis::pacing::{FrameBudgetTarget, PacingConfig, analyze_session_pacing};
use perfkit_benchmark::{BenchmarkCatalog, import_file};
use perfkit_protocol::{SessionDocument, parse_and_validate};
use serde_json::json;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

pub const EXIT_OK: u8 = 0;
pub const EXIT_USAGE_OR_IO: u8 = 1;
pub const EXIT_VALIDATION: u8 = 2;
pub const EXIT_REGRESSED: u8 = 3;
pub const EXIT_INCONCLUSIVE_OR_INCOMPATIBLE: u8 = 4;

fn load_any_session(
    path: &Path,
    console_hint: Option<&str>,
) -> Result<SessionDocument, (u8, String)> {
    let bytes =
        fs::read(path).map_err(|e| (EXIT_USAGE_OR_IO, format!("{}: {e}", path.display())))?;
    let val: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| {
        (
            EXIT_VALIDATION,
            format!("{}: invalid JSON: {e}", path.display()),
        )
    })?;
    if val.get("schema_version").is_some() {
        let (doc, _) = parse_and_validate(&bytes)
            .map_err(|e| (EXIT_VALIDATION, format!("{}: {e}", path.display())))?;
        Ok(doc)
    } else if val.get("schema").and_then(|v| v.as_str()) == Some("ps5vk-benchmark-2") {
        let imp = import_file(path, Some("cli"), console_hint)
            .map_err(|e| (EXIT_VALIDATION, format!("{e}")))?;
        Ok(imp.session)
    } else {
        Err((
            EXIT_VALIDATION,
            format!(
                "{}: unrecognized schema (expected perfkit-session-1 or ps5vk-benchmark-2)",
                path.display()
            ),
        ))
    }
}

fn parse_target_fps(raw: &str) -> FrameBudgetTarget {
    match raw {
        "30" => FrameBudgetTarget::Fps30,
        "40" => FrameBudgetTarget::Fps40,
        "60" => FrameBudgetTarget::Fps60,
        "90" => FrameBudgetTarget::Fps90,
        "120" => FrameBudgetTarget::Fps120,
        other => FrameBudgetTarget::Custom(other.parse().unwrap_or(60)),
    }
}

fn fmt_opt_ms(ns: Option<u64>) -> String {
    ns.map(|v| format!("{:.3}", (v as f64) / 1e6))
        .unwrap_or_else(|| "indisponível".into())
}

fn fmt_opt_f64(val: Option<f64>, digits: usize) -> String {
    val.map(|v| format!("{v:.digits$}"))
        .unwrap_or_else(|| "indisponível".into())
}

fn generate_marco1_reports(out_dir: &Path) -> Result<(), (u8, String)> {
    let sources = [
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

    let mut catalog = BenchmarkCatalog::new();
    for (folder, label, hint) in sources {
        let p = Path::new(folder);
        if !p.is_dir() {
            return Err((
                EXIT_USAGE_OR_IO,
                format!("missing real dataset folder: {folder}"),
            ));
        }
        catalog
            .import_folder(p, Some(label), hint)
            .map_err(|e| (EXIT_VALIDATION, format!("import error in {folder}: {e}")))?;
    }

    fs::create_dir_all(out_dir).map_err(|e| (EXIT_USAGE_OR_IO, e.to_string()))?;

    let mut pace_md = String::new();
    let _ = writeln!(
        pace_md,
        "# Relatório de Frame Pacing — Datasets Reais (`08-PACE`)\n"
    );
    let _ = writeln!(
        pace_md,
        "- **Total importado**: {} arquivos `ps5vk-benchmark-2` (0 sobrescritas, {} colisões de chave exata).",
        catalog.len(),
        catalog.collisions.len()
    );
    let _ = writeln!(
        pace_md,
        "- **Estimador**: `nearest-rank` · **Mínimo para caudas**: `p95 >= 20`, `p99 / 1% Low >= 100`, `p99.9 / 0.1% Low >= 1.000`."
    );
    let _ = writeln!(
        pace_md,
        "- **Apresentação**: `api_return_only` (intervalos do loop de quadros / retorno de API, sem telemetria física de scanout).\n"
    );
    let _ = writeln!(pace_md, "## Destaques PS5 Fat (`RADV NAVI21`, 3840x2160)\n");
    let _ = writeln!(
        pace_md,
        "| Sessão | Build | Cenário | Meta | Amostras | FPS médio | 1% Low | 0.1% Low | p50 (ms) | p95 (ms) | p99 (ms) | p99.9 (ms) | MAD (ms) | Violações | Stutters | Microstutters | Máx. lentos consec. |"
    );
    let _ = writeln!(
        pace_md,
        "|---|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|"
    );

    let highlights = [
        "orbitalstation.balanced",
        "orbitalstation.extreme",
        "orbitalstation.quality",
        "orbitalstation.high",
        "orbitalstation.economy",
        "descriptorbenchmark.each",
        "multithreadrecording",
        "pipelinecache",
        "ssao",
        "ssr",
        "raytracingao",
        "raytracingreflections.most",
    ];

    for rec in catalog.records() {
        if !rec.key.device_id.starts_with("PS5")
            || !highlights.contains(&rec.key.scenario_full.as_str())
        {
            continue;
        }
        let target = if rec.key.scenario_full.contains("extreme") {
            FrameBudgetTarget::Fps30
        } else {
            FrameBudgetTarget::Fps60
        };
        let rep = analyze_session_pacing(
            &rec.session,
            PacingConfig {
                display_refresh_mhz: Some(59_940),
                ..PacingConfig::for_target(target)
            },
        );
        let _ = writeln!(
            pace_md,
            "| `{}` | `{}` | `{}` | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
            rec.key.session_id,
            rec.key.build_id,
            rec.key.scenario_full,
            rep.target_fps,
            rep.valid_intervals,
            fmt_opt_f64(rep.avg_fps, 2),
            fmt_opt_f64(rep.one_percent_low_fps, 2),
            fmt_opt_f64(rep.point_one_percent_low_fps, 2),
            fmt_opt_ms(rep.p50_ns),
            fmt_opt_ms(rep.p95_ns),
            fmt_opt_ms(rep.p99_ns),
            fmt_opt_ms(rep.p999_ns),
            fmt_opt_f64(rep.mad_ns.map(|v| v / 1e6), 4),
            rep.budget_violations,
            rep.stutter_count,
            rep.microstutter_count,
            rep.max_consecutive_slow_frames
        );
    }

    fs::write(out_dir.join("frame-pacing-real-datasets.md"), pace_md)
        .map_err(|e| (EXIT_USAGE_OR_IO, e.to_string()))?;

    let mut ab_md = String::new();
    let _ = writeln!(
        ab_md,
        "# Relatório Comparativo A/B — Datasets Reais (`11-AB`)\n"
    );
    let _ = writeln!(
        ab_md,
        "| Cenário | Baseline | Candidata | Veredito | Motivos |"
    );
    let _ = writeln!(ab_md, "|---|---|---|---|---|");
    for (scenario, lp, rp) in [
        ("orbitalstation.balanced", "ps5_67", "ps5_15min"),
        ("orbitalstation.extreme", "ps5_67", "ps5_reopen"),
        ("orbitalstation.balanced", "ps5_67", "pc_short_67"),
        ("orbitalstation.extreme", "pc_short_67", "pc_reopen_10"),
    ] {
        let a = catalog
            .records()
            .iter()
            .find(|r| r.key.scenario_full == scenario && r.key.session_id.starts_with(lp));
        let b = catalog
            .records()
            .iter()
            .find(|r| r.key.scenario_full == scenario && r.key.session_id.starts_with(rp));
        if let (Some(a), Some(b)) = (a, b) {
            let cmp = compare_sessions(&a.session, &b.session, ComparisonThresholds::default());
            let _ = writeln!(
                ab_md,
                "| `{scenario}` | {} / `{}` | {} / `{}` | **{:?}** | {} |",
                a.session.hardware,
                a.session.build_id,
                b.session.hardware,
                b.session.build_id,
                cmp.overall_verdict,
                cmp.reasons.join("; ")
            );
        }
    }
    fs::write(out_dir.join("comparacao-ab-real-datasets.md"), ab_md)
        .map_err(|e| (EXIT_USAGE_OR_IO, e.to_string()))?;
    println!(
        "Generated reports in {} (imported={})",
        out_dir.display(),
        catalog.len()
    );
    Ok(())
}

fn print_help() {
    println!(
        "perfkit-cli — PS5-PerfKit Host CLI\n\n\
         USAGE:\n\
         \x20 perfkit-cli import <folder> --out <bundle.json> [--hint fat|slim|pro]\n\
         \x20 perfkit-cli summary <input.json> [--format json|csv|html|perfetto] [--target-fps 60] [--out <file>]\n\
         \x20 perfkit-cli compare <baseline.json> <candidate.json> [--format json|html] [--out <file>]\n\
         \x20 perfkit-cli marco1-reports <out_dir>\n\n\
         EXIT CODES:\n\
         \x20 0 = OK / IMPROVED / STABLE\n\
         \x20 1 = usage or I/O error\n\
         \x20 2 = schema or data validation failure\n\
         \x20 3 = REGRESSED\n\
         \x20 4 = INCONCLUSIVE or INCOMPATIBLE"
    );
}

fn run_cli(args: &[String]) -> Result<u8, (u8, String)> {
    if args.len() < 2 || matches!(args[1].as_str(), "-h" | "--help" | "help") {
        print_help();
        return Ok(EXIT_OK);
    }

    match args[1].as_str() {
        "marco1-reports" => {
            let out = args
                .get(2)
                .map(Path::new)
                .unwrap_or(Path::new("docs/relatorios"));
            generate_marco1_reports(out)?;
            Ok(EXIT_OK)
        }
        "import" => {
            let folder = args
                .get(2)
                .ok_or((EXIT_USAGE_OR_IO, "import requires <folder>".to_string()))?;
            let mut out_path: Option<&str> = None;
            let mut hint: Option<&str> = None;
            let mut i = 3;
            while i < args.len() {
                match args[i].as_str() {
                    "--out" => {
                        out_path = args.get(i + 1).map(String::as_str);
                        i += 2;
                    }
                    "--hint" => {
                        hint = args.get(i + 1).map(String::as_str);
                        i += 2;
                    }
                    other => return Err((EXIT_USAGE_OR_IO, format!("unknown flag: {other}"))),
                }
            }
            let mut catalog = BenchmarkCatalog::new();
            catalog
                .import_folder(Path::new(folder), None, hint)
                .map_err(|e| (EXIT_VALIDATION, e.to_string()))?;
            let sessions: Vec<&SessionDocument> =
                catalog.records().iter().map(|r| &r.session).collect();
            let payload = serde_json::to_string_pretty(&json!({
                "schema": "perfkit-catalog-1",
                "count": sessions.len(),
                "collisions": catalog.collisions,
                "sessions": sessions
            }))
            .map_err(|e| (EXIT_USAGE_OR_IO, e.to_string()))?;
            if let Some(out) = out_path {
                fs::write(out, payload).map_err(|e| (EXIT_USAGE_OR_IO, e.to_string()))?;
            } else {
                println!("{payload}");
            }
            Ok(EXIT_OK)
        }
        "summary" => {
            let input = args.get(2).ok_or((
                EXIT_USAGE_OR_IO,
                "summary requires <input.json>".to_string(),
            ))?;
            let mut format = "json";
            let mut target = FrameBudgetTarget::Fps60;
            let mut out_path: Option<&str> = None;
            let mut max_frames = 2000usize;
            let mut i = 3;
            while i < args.len() {
                match args[i].as_str() {
                    "--format" => {
                        format = args.get(i + 1).map(String::as_str).unwrap_or("json");
                        i += 2;
                    }
                    "--target-fps" => {
                        target =
                            parse_target_fps(args.get(i + 1).map(String::as_str).unwrap_or("60"));
                        i += 2;
                    }
                    "--max-frames" => {
                        max_frames = args.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(2000);
                        i += 2;
                    }
                    "--out" => {
                        out_path = args.get(i + 1).map(String::as_str);
                        i += 2;
                    }
                    other => return Err((EXIT_USAGE_OR_IO, format!("unknown flag: {other}"))),
                }
            }
            let session = load_any_session(Path::new(input), None)?;
            let pacing = analyze_session_pacing(&session, PacingConfig::for_target(target));
            let rendered = match format {
                "json" => serde_json::to_string_pretty(&json!({
                    "session_id": session.session_id,
                    "build_id": session.build_id,
                    "hardware": session.hardware,
                    "scenario": session.scenario,
                    "complete": session.complete,
                    "pacing": pacing
                }))
                .map_err(|e| (EXIT_USAGE_OR_IO, e.to_string()))?,
                "csv" => export_session_csv(&session, &pacing),
                "html" => export_session_html(&session, &pacing),
                "perfetto" => {
                    serde_json::to_string_pretty(&export_perfetto_json(&session, max_frames))
                        .map_err(|e| (EXIT_USAGE_OR_IO, e.to_string()))?
                }
                other => return Err((EXIT_USAGE_OR_IO, format!("unknown format: {other}"))),
            };
            if let Some(out) = out_path {
                fs::write(out, rendered).map_err(|e| (EXIT_USAGE_OR_IO, e.to_string()))?;
            } else {
                println!("{rendered}");
            }
            Ok(EXIT_OK)
        }
        "compare" => {
            let base_p = args.get(2).ok_or((
                EXIT_USAGE_OR_IO,
                "compare requires <baseline.json> <candidate.json>".to_string(),
            ))?;
            let cand_p = args.get(3).ok_or((
                EXIT_USAGE_OR_IO,
                "compare requires <candidate.json>".to_string(),
            ))?;
            let mut format = "json";
            let mut out_path: Option<&str> = None;
            let mut i = 4;
            while i < args.len() {
                match args[i].as_str() {
                    "--format" => {
                        format = args.get(i + 1).map(String::as_str).unwrap_or("json");
                        i += 2;
                    }
                    "--out" => {
                        out_path = args.get(i + 1).map(String::as_str);
                        i += 2;
                    }
                    other => return Err((EXIT_USAGE_OR_IO, format!("unknown flag: {other}"))),
                }
            }
            let base = load_any_session(Path::new(base_p), None)?;
            let cand = load_any_session(Path::new(cand_p), None)?;
            let report = compare_sessions(&base, &cand, ComparisonThresholds::default());
            let rendered = match format {
                "json" => serde_json::to_string_pretty(&report)
                    .map_err(|e| (EXIT_USAGE_OR_IO, e.to_string()))?,
                "html" => export_comparison_html(&report),
                other => return Err((EXIT_USAGE_OR_IO, format!("unknown format: {other}"))),
            };
            if let Some(out) = out_path {
                fs::write(out, rendered).map_err(|e| (EXIT_USAGE_OR_IO, e.to_string()))?;
            } else {
                println!("{rendered}");
            }
            let code = match report.overall_verdict {
                Verdict::Improved | Verdict::Stable => EXIT_OK,
                Verdict::Regressed => EXIT_REGRESSED,
                Verdict::Inconclusive | Verdict::Incompatible => EXIT_INCONCLUSIVE_OR_INCOMPATIBLE,
            };
            Ok(code)
        }
        other => Err((EXIT_USAGE_OR_IO, format!("unknown subcommand: {other}"))),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    match run_cli(&args) {
        Ok(code) => ExitCode::from(code),
        Err((code, msg)) => {
            eprintln!("perfkit-cli error: {msg}");
            ExitCode::from(code)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use perfkit_protocol::{
        FramePhase, FrameRecord, MemoryRecord, PERFKIT_SCHEMA_VERSION, SeriesRecord,
    };
    use std::collections::BTreeMap;

    fn sample_unicode_and_injection_session() -> SessionDocument {
        SessionDocument {
            schema_version: PERFKIT_SCHEMA_VERSION.into(),
            synthetic: true,
            session_id: "=HYPERLINK(\"http://evil\")".into(),
            build_id: "+build<script>alert(1)</script>".into(),
            commit_sha: None,
            sdk_sha: None,
            vulkan_sha: None,
            firmware: None,
            hardware: "PS5 Fat — Estação Orbital 🚀".into(),
            hardware_confirmed: false,
            driver: "0x1".into(),
            clock_source: "simulated".into(),
            clock_frequency_hz: Some(1_000_000_000),
            clock_domain: "simulated_ns".into(),
            resolution: [3840, 2160],
            render_scale: Some(1.0),
            graphics_settings: BTreeMap::new(),
            scenario: "@SUM(A1:A9) café & <tag>".into(),
            load: "".into(),
            seed: Some(0),
            warmup_frames: 0,
            measured_frames: 2,
            repeats: 1,
            instrumentation_mode: "LIGHT".into(),
            instrumentation_overhead_ns: None,
            dropped_events: 0,
            complete: false,
            omitted_reason: None,
            failure_reason: Some("partial".into()),
            source_schema: None,
            source_sha256: None,
            series: vec![SeriesRecord {
                repetition: 0,
                mode: "default".into(),
                create_ns: Some(1000),
                passes: Vec::new(),
                memory: MemoryRecord::default(),
                counters: BTreeMap::new(),
                frames: vec![
                    FrameRecord {
                        frame_index: 0,
                        measured: true,
                        phase: FramePhase::Measured,
                        interval_ns: None,
                        cpu_ns: Some(500_000),
                        gpu_ns: None,
                        wait_ns: Some(100_000),
                        present_ns: Some(5_000),
                        pass_ns: None,
                        clock_domain: None,
                    },
                    FrameRecord {
                        frame_index: 1,
                        measured: true,
                        phase: FramePhase::Measured,
                        interval_ns: Some(16_666_667),
                        cpu_ns: Some(600_000),
                        gpu_ns: Some(4_000_000),
                        wait_ns: Some(15_000_000),
                        present_ns: Some(6_000),
                        pass_ns: None,
                        clock_domain: None,
                    },
                ],
                quality: None,
            }],
            events: Vec::new(),
        }
    }

    #[test]
    fn html_escaping_csv_formula_protection_unicode_and_reproducibility() {
        let sess = sample_unicode_and_injection_session();
        let pacing =
            analyze_session_pacing(&sess, PacingConfig::for_target(FrameBudgetTarget::Fps60));

        // Reproducible byte-identical HTML with full escaping and UTF-8 Unicode.
        let html1 = export_session_html(&sess, &pacing);
        let html2 = export_session_html(&sess, &pacing);
        assert_eq!(html1, html2);
        assert!(!html1.contains("<script>"));
        assert!(html1.contains("&lt;script&gt;"));
        assert!(html1.contains("Estação Orbital 🚀"));
        assert!(html1.contains("café"));

        // Formula injection cells neutralized with leading apostrophe.
        let csv = export_session_csv(&sess, &pacing);
        assert!(csv.contains("\"'=HYPERLINK("));
        assert!(csv.contains("'+build<script>"));
        assert!(csv.contains("'@SUM(A1:A9) café"));

        // Perfetto JSON separates CPU (pid=1) and GPU (pid=2) tracks explicitly.
        let perf = export_perfetto_json(&sess, 100);
        assert_eq!(perf["otherData"]["cpu_gpu_calibrated"], json!(false));
        let trace_events = perf["traceEvents"].as_array().unwrap();
        assert!(
            trace_events
                .iter()
                .any(|e| e["pid"] == 1 && e["cat"] == "cpu")
        );
        assert!(
            trace_events
                .iter()
                .any(|e| e["pid"] == 2 && e["cat"] == "gpu")
        );
    }

    #[test]
    fn exports_large_real_ps5_54k_capture_when_present() {
        let path = Path::new(r"C:\Dev\output\scen\ps5-15min\orbitalstation.balanced.json");
        if !path.is_file() {
            return;
        }
        let sess = load_any_session(path, None).unwrap();
        let pacing =
            analyze_session_pacing(&sess, PacingConfig::for_target(FrameBudgetTarget::Fps60));
        let html = export_session_html(&sess, &pacing);
        assert!(html.contains("53999"));
        let perf = export_perfetto_json(&sess, 500);
        assert_eq!(perf["otherData"]["frames_exported"], json!(500));
    }
}
