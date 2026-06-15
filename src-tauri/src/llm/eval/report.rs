//! Human table + portable JSON/JSONL eval report (D-19).
//!
//! The [`Report`] is the portable, inspectable artifact the eval CLI emits: one row
//! per {model, backend, hardware} × verb recording latency, parse-validity,
//! value-accuracy, plus peak-memory and time-to-first-token (Pitfall 6 — weaker
//! hardware is a FIRST-CLASS row, so the cross-hardware comparison the project
//! requires is in the schema even when only one machine is populated).
//!
//! Two outputs (D-19): a human-readable table ([`Report::to_table`], plain
//! `std::fmt`/`String`, no extra dep) for the operator at the terminal, AND the
//! portable JSON/JSONL via `serde_json` (the round-trippable artifact other tools /
//! later runs consume). The struct mirrors `store/views.rs`'s row-struct derive
//! convention (`#[derive(Debug, Clone, PartialEq, Serialize, ...)]`), adding
//! `Deserialize` because the report is read back (round-trip), unlike a UI-only row.

use serde::{Deserialize, Serialize};

/// One measured row: a single verb on a single {model, backend, hardware} triple
/// (D-19). Mirrors the `views.rs` row-struct convention; `Deserialize` is added so
/// the portable artifact round-trips.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReportRow {
    /// The model id under test (e.g. `"mlx-community/parse-clarify"`).
    pub model: String,
    /// The backend identity (e.g. `"mlx@localhost:1234"`, or `"stub"` for a dry run).
    pub backend: String,
    /// The hardware the run executed on (e.g. `"m3-max"`, `"cuda-4090"`). Pitfall 6:
    /// weaker hardware is a first-class row, so this is always recorded.
    pub hardware: String,
    /// The verb measured on this row (`"parse"`, `"clarify_route"`).
    pub verb: String,
    /// Mean per-call latency in milliseconds (timed with `std::time::Instant`).
    pub latency_ms: f64,
    /// Fraction of calls whose decoded output passed the jsonschema backstop
    /// (structurally valid + deserializable). Parse-VALIDITY, distinct from value.
    pub parse_validity: f64,
    /// Fraction of value-bearing fields scored correct (the scorer's `value_accuracy`
    /// aggregated for this verb) — the VALUE the gate consumes, not parse-rate.
    pub value_accuracy: f64,
    /// Peak resident memory observed during the run, in megabytes (Pitfall 6). `None`
    /// when the runner could not measure it (e.g. the model-free `--stub` dry run).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peak_memory_mb: Option<f64>,
    /// Time-to-first-token in milliseconds (Pitfall 6 — latency's interactivity half).
    /// `None` when not measurable (e.g. the `--stub` dry run has no token stream).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_to_first_token_ms: Option<f64>,
}

/// The full eval report (D-19): the rows plus the metadata identifying the run. The
/// portable JSON/JSONL artifact (`serde_json`) AND the human table (`to_table`) are
/// both derived from this one value, so they never drift.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    /// When the run was produced (ISO-8601), for the inspectable artifact's provenance.
    pub generated_at: String,
    /// One row per {model, backend, hardware} × verb.
    pub rows: Vec<ReportRow>,
}

impl Report {
    /// Render a plain-text human table to a `String` (D-19 operator output). Uses
    /// only `std::fmt` column padding — no table crate — so it carries no dependency.
    pub fn to_table(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("eval report ({})\n", self.generated_at));
        out.push_str(&format!(
            "{:<28} {:<22} {:<12} {:<14} {:>10} {:>9} {:>9} {:>9} {:>9}\n",
            "model", "backend", "hardware", "verb",
            "latency_ms", "parse_v", "value_acc", "peak_mb", "ttft_ms",
        ));
        for r in &self.rows {
            let peak = r
                .peak_memory_mb
                .map(|m| format!("{m:.1}"))
                .unwrap_or_else(|| "-".to_string());
            let ttft = r
                .time_to_first_token_ms
                .map(|t| format!("{t:.1}"))
                .unwrap_or_else(|| "-".to_string());
            out.push_str(&format!(
                "{:<28} {:<22} {:<12} {:<14} {:>10.2} {:>9.3} {:>9.3} {:>9} {:>9}\n",
                r.model, r.backend, r.hardware, r.verb,
                r.latency_ms, r.parse_validity, r.value_accuracy, peak, ttft,
            ));
        }
        out
    }

    /// The portable JSON artifact (D-19) — pretty-printed for inspectability.
    pub fn to_json(&self) -> serde_json::Result<String> {
        serde_json::to_string_pretty(self)
    }

    /// The portable JSONL artifact (D-19) — one row object per line, for streaming /
    /// append-friendly tooling. Each line round-trips a [`ReportRow`].
    pub fn to_jsonl(&self) -> serde_json::Result<String> {
        let mut out = String::new();
        for r in &self.rows {
            out.push_str(&serde_json::to_string(r)?);
            out.push('\n');
        }
        Ok(out)
    }
}

// Tests at the file's top level (NOT a nested mod) so the path is exactly
// `llm::eval::report_round_trips_json`, matching the plan's filter as a contiguous
// substring. Model-free: the Report is plain data; no model / network.
#[cfg(test)]
fn sample_report() -> Report {
    Report {
        generated_at: "2026-06-15T00:00:00Z".to_string(),
        rows: vec![
            ReportRow {
                model: "mlx-community/parse-clarify".to_string(),
                backend: "mlx@localhost:1234".to_string(),
                hardware: "m3-max".to_string(),
                verb: "parse".to_string(),
                latency_ms: 42.5,
                parse_validity: 1.0,
                value_accuracy: 0.9,
                peak_memory_mb: Some(312.0),
                time_to_first_token_ms: Some(18.0),
            },
            ReportRow {
                model: "mlx-community/parse-clarify".to_string(),
                backend: "mlx@localhost:1234".to_string(),
                hardware: "m3-max".to_string(),
                verb: "clarify_route".to_string(),
                latency_ms: 55.0,
                parse_validity: 1.0,
                value_accuracy: 0.8,
                peak_memory_mb: None,
                time_to_first_token_ms: None,
            },
        ],
    }
}

/// A [`Report`] serializes to JSON and deserializes back to an EQUAL value (D-19
/// round-trip), and the JSON carries the per {model,backend,hardware}×verb rows with
/// the latency / parse_validity / value_accuracy fields (plus the peak/ttft columns).
#[cfg(test)]
#[test]
fn report_round_trips_json() {
    let report = sample_report();

    // Round-trip: serialize → deserialize → equal value.
    let json = report.to_json().expect("report serializes to JSON");
    let back: Report = serde_json::from_str(&json).expect("report deserializes from JSON");
    assert_eq!(report, back, "Report must round-trip JSON to an equal value");

    // The JSON carries the per-row identity + the three core metrics.
    assert!(json.contains("\"model\""));
    assert!(json.contains("\"backend\""));
    assert!(json.contains("\"hardware\""));
    assert!(json.contains("\"verb\""));
    assert!(json.contains("\"latency_ms\""));
    assert!(json.contains("\"parse_validity\""));
    assert!(json.contains("\"value_accuracy\""));

    // Two verbs × one {model,backend,hardware} triple → two rows.
    assert_eq!(back.rows.len(), 2);
    assert!(back.rows.iter().any(|r| r.verb == "parse"));
    assert!(back.rows.iter().any(|r| r.verb == "clarify_route"));

    // JSONL: one row object per line, each round-trips a ReportRow.
    let jsonl = report.to_jsonl().expect("report emits JSONL");
    let lines: Vec<&str> = jsonl.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(lines.len(), 2, "one JSONL line per row");
    for line in lines {
        let row: ReportRow = serde_json::from_str(line).expect("each JSONL line is a ReportRow");
        assert!(EVAL_VERB_NAMES.contains(&row.verb.as_str()));
    }

    // The human table renders every row + the metric columns (operator output).
    let table = report.to_table();
    assert!(table.contains("value_acc"));
    assert!(table.contains("parse"));
    assert!(table.contains("clarify_route"));
}

#[cfg(test)]
const EVAL_VERB_NAMES: &[&str] = &["parse", "clarify_route"];
