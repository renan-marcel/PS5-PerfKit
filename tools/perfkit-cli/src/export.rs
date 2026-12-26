// SPDX-License-Identifier: MIT OR Apache-2.0
//! Deterministic offline exporters for JSON, formula-safe CSV, escaped local HTML,
//! and Perfetto-compatible trace JSON with separated uncalibrated CPU/GPU tracks.

use perfkit_analysis::ab::AbComparisonReport;
use perfkit_analysis::pacing::FramePacingReport;
use perfkit_protocol::SessionDocument;
use serde_json::{Value, json};
use std::fmt::Write as _;

/// Escape HTML special characters (`&`, `<`, `>`, `"`, `'`) to prevent markup/script injection.
pub fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Neutralize spreadsheet formula injection (`=`, `+`, `-`, `@`, `\t`, `\r`) and quote RFC-4180 CSV.
pub fn csv_safe_cell(raw: &str) -> String {
    let neutralized = match raw.chars().next() {
        Some('=' | '+' | '-' | '@' | '\t' | '\r') => format!("'{raw}"),
        _ => raw.to_string(),
    };
    if neutralized.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", neutralized.replace('"', "\"\""))
    } else {
        neutralized
    }
}

/// Export session summary + measured frames to formula-safe CSV.
pub fn export_session_csv(session: &SessionDocument, pacing: &FramePacingReport) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "session_id,build_id,hardware,scenario,repetition,frame_index,measured,interval_ns,cpu_ns,gpu_ns,wait_ns,present_ns,target_fps"
    );
    let sid = csv_safe_cell(&session.session_id);
    let bid = csv_safe_cell(&session.build_id);
    let hw = csv_safe_cell(&session.hardware);
    let sc = csv_safe_cell(&session.scenario);
    let opt = |v: Option<u64>| v.map(|x| x.to_string()).unwrap_or_default();

    for series in &session.series {
        for f in &series.frames {
            let _ = writeln!(
                out,
                "{sid},{bid},{hw},{sc},{},{},{},{},{},{},{},{},{}",
                series.repetition,
                f.frame_index,
                u8::from(f.measured),
                opt(f.interval_ns),
                opt(f.cpu_ns),
                opt(f.gpu_ns),
                opt(f.wait_ns),
                opt(f.present_ns),
                pacing.target_fps
            );
        }
    }
    out
}

/// Export self-contained offline HTML summary report with full HTML escaping and UTF-8.
pub fn export_session_html(session: &SessionDocument, pacing: &FramePacingReport) -> String {
    let ms = |v: Option<u64>| {
        v.map(|x| format!("{:.3} ms", (x as f64) / 1e6))
            .unwrap_or_else(|| "indisponível".into())
    };
    let fps = |v: Option<f64>| {
        v.map(|x| format!("{x:.2} FPS"))
            .unwrap_or_else(|| "indisponível".into())
    };

    let mut html = String::new();
    let _ = writeln!(html, "<!DOCTYPE html>");
    let _ = writeln!(html, "<html lang=\"pt-BR\"><head><meta charset=\"utf-8\">");
    let _ = writeln!(
        html,
        "<title>PS5-PerfKit — {}</title>",
        escape_html(&session.scenario)
    );
    let _ = writeln!(
        html,
        "<style>body{{font-family:system-ui,sans-serif;margin:24px;color:#111}}table{{border-collapse:collapse;margin-top:12px}}th,td{{border:1px solid #ccc;padding:6px 10px;text-align:left}}th{{background:#f4f4f4}}.warn{{color:#8a4b00}}</style>"
    );
    let _ = writeln!(html, "</head><body>");
    let _ = writeln!(
        html,
        "<h1>PS5-PerfKit — {}</h1>",
        escape_html(&session.scenario)
    );
    let _ = writeln!(
        html,
        "<p><strong>Sessão:</strong> {} · <strong>Build:</strong> {} · <strong>Hardware:</strong> {} · <strong>Resolução:</strong> {}x{} · <strong>Completa:</strong> {}</p>",
        escape_html(&session.session_id),
        escape_html(&session.build_id),
        escape_html(&session.hardware),
        session.resolution[0],
        session.resolution[1],
        session.complete
    );
    let _ = writeln!(
        html,
        "<table><thead><tr><th>Métrica</th><th>Valor</th></tr></thead><tbody>"
    );
    for (k, v) in [
        ("Meta", format!("{} FPS", pacing.target_fps)),
        ("Amostras válidas", pacing.valid_intervals.to_string()),
        ("FPS médio", fps(pacing.avg_fps)),
        ("1% Low", fps(pacing.one_percent_low_fps)),
        ("0.1% Low", fps(pacing.point_one_percent_low_fps)),
        ("p50", ms(pacing.p50_ns)),
        ("p95", ms(pacing.p95_ns)),
        ("p99", ms(pacing.p99_ns)),
        ("p99.9", ms(pacing.p999_ns)),
        ("Máximo", ms(pacing.max_ns)),
        (
            "Violações de orçamento",
            pacing.budget_violations.to_string(),
        ),
        (
            "Stutters / Microstutters",
            format!("{} / {}", pacing.stutter_count, pacing.microstutter_count),
        ),
    ] {
        let _ = writeln!(
            html,
            "<tr><td>{}</td><td>{}</td></tr>",
            escape_html(k),
            escape_html(&v)
        );
    }
    let _ = writeln!(html, "</tbody></table>");
    if !pacing.warnings.is_empty() {
        let _ = writeln!(html, "<h2>Avisos</h2><ul>");
        for w in &pacing.warnings {
            let _ = writeln!(html, "<li class=\"warn\">{}</li>", escape_html(w));
        }
        let _ = writeln!(html, "</ul>");
    }
    let _ = writeln!(html, "</body></html>");
    html
}

/// Export Perfetto-compatible Chrome Trace Event JSON (`traceEvents`), keeping
/// CPU (`pid=1`) and GPU (`pid=2`) on strictly separated tracks when uncalibrated.
pub fn export_perfetto_json(session: &SessionDocument, max_frames: usize) -> Value {
    let mut events: Vec<Value> = Vec::new();

    // Explicit track metadata separating uncalibrated CPU and GPU domains.
    events.push(json!({
        "name": "process_name",
        "ph": "M",
        "pid": 1,
        "tid": 0,
        "args": { "name": format!("CPU ({} / {})", session.clock_domain, session.scenario) }
    }));
    events.push(json!({
        "name": "process_name",
        "ph": "M",
        "pid": 2,
        "tid": 0,
        "args": { "name": "GPU (uncalibrated_relative_track)" }
    }));

    let mut cpu_cursor_us: f64 = 0.0;
    let mut gpu_cursor_us: f64 = 0.0;
    let mut emitted_frames = 0usize;

    for series in &session.series {
        for f in &series.frames {
            if emitted_frames >= max_frames {
                break;
            }
            emitted_frames += 1;
            let step_us = f
                .interval_ns
                .map(|ns| (ns as f64) / 1_000.0)
                .unwrap_or_else(|| {
                    (f.cpu_ns.unwrap_or(0) + f.wait_ns.unwrap_or(0) + f.present_ns.unwrap_or(0))
                        as f64
                        / 1_000.0
                });

            if let Some(cpu_ns) = f.cpu_ns {
                events.push(json!({
                    "name": format!("frame_{}_cpu", f.frame_index),
                    "cat": "cpu",
                    "ph": "X",
                    "ts": cpu_cursor_us,
                    "dur": (cpu_ns as f64) / 1_000.0,
                    "pid": 1,
                    "tid": series.repetition + 1,
                    "args": { "measured": f.measured, "frame": f.frame_index }
                }));
            }
            if let Some(wait_ns) = f.wait_ns {
                events.push(json!({
                    "name": "wait",
                    "cat": "wait",
                    "ph": "X",
                    "ts": cpu_cursor_us + (f.cpu_ns.unwrap_or(0) as f64) / 1_000.0,
                    "dur": (wait_ns as f64) / 1_000.0,
                    "pid": 1,
                    "tid": series.repetition + 101
                }));
            }
            if let Some(gpu_ns) = f.gpu_ns {
                events.push(json!({
                    "name": format!("frame_{}_gpu", f.frame_index),
                    "cat": "gpu",
                    "ph": "X",
                    "ts": gpu_cursor_us,
                    "dur": (gpu_ns as f64) / 1_000.0,
                    "pid": 2,
                    "tid": series.repetition + 1,
                    "args": { "uncalibrated_vs_cpu": true }
                }));
            }
            cpu_cursor_us += step_us.max(1.0);
            gpu_cursor_us += step_us.max(1.0);
        }
    }

    json!({
        "displayTimeUnit": "ms",
        "otherData": {
            "schema": "perfkit-perfetto-compat-1",
            "session_id": session.session_id,
            "build_id": session.build_id,
            "scenario": session.scenario,
            "cpu_gpu_calibrated": false,
            "complete": session.complete,
            "frames_exported": emitted_frames
        },
        "traceEvents": events
    })
}

/// Export escaped local HTML report for an A/B comparison.
pub fn export_comparison_html(report: &AbComparisonReport) -> String {
    let mut html = String::new();
    let _ = writeln!(
        html,
        "<!DOCTYPE html><html lang=\"pt-BR\"><head><meta charset=\"utf-8\">"
    );
    let _ = writeln!(
        html,
        "<title>PS5-PerfKit A/B — {}</title></head><body>",
        escape_html(&report.scenario)
    );
    let _ = writeln!(
        html,
        "<h1>A/B: {} — {:?}</h1>",
        escape_html(&report.scenario),
        report.overall_verdict
    );
    let _ = writeln!(
        html,
        "<p>Baseline: {} ({}) vs Candidata: {} ({})</p>",
        escape_html(&report.baseline_build_id),
        escape_html(&report.baseline_hardware),
        escape_html(&report.candidate_build_id),
        escape_html(&report.candidate_hardware)
    );
    let _ = writeln!(
        html,
        "<table><thead><tr><th>Métrica</th><th>Baseline</th><th>Candidata</th><th>Delta %</th><th>Veredito</th></tr></thead><tbody>"
    );
    for m in &report.metrics {
        let _ = writeln!(
            html,
            "<tr><td>{}</td><td>{:?}</td><td>{:?}</td><td>{:?}</td><td>{:?}</td></tr>",
            escape_html(&m.name),
            m.baseline,
            m.candidate,
            m.rel_delta_pct,
            m.verdict
        );
    }
    let _ = writeln!(html, "</tbody></table></body></html>");
    html
}
