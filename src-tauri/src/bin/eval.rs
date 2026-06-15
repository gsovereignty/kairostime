//! Operator-facing eval / benchmark CLI (D-19, MODEL-02).
//!
//! A SEPARATE binary, deliberately OUTSIDE the Tauri command surface (D-18 /
//! T-01-11): it is never registered in the `invoke_handler` and the UI cannot reach
//! it. It replays each structured verb (`parse`, `clarify_route`) against a
//! config-selected backend — or the model-free [`StubBackend`] under `--stub` for an
//! offline dry run — times each call with [`std::time::Instant`] (NOT criterion;
//! RESEARCH A1), aggregates latency + parse-validity + value-accuracy per
//! {model, backend, hardware} into a [`Report`], runs the adoption [`gate`], and
//! emits BOTH a human table (stdout) AND a portable JSON/JSONL report (`--output`).
//!
//! Cross-hardware (Pitfall 6 / Open Question 2): the report schema carries a
//! `hardware` column on every row, so multiple machines are first-class. With one
//! machine a single populated row + the schema proves the capability; the LIVE run
//! against a real model on real hardware is the human-verify step in Plan 06. The
//! `--stub` path here is fully offline (no network, no model).

use std::path::PathBuf;
use std::time::Instant;

use clap::{Parser, ValueEnum};

use kairostime_tauri::llm::backend::{Availability, LlmBackend, ParseOut, RouteOut};
use kairostime_tauri::llm::config::LlmConfig;
use kairostime_tauri::llm::eval::fixtures::{load_parse_gold, load_route_gold};
use kairostime_tauri::llm::eval::report::{Report, ReportRow};
use kairostime_tauri::llm::eval::score::{score_parse, score_route};
use kairostime_tauri::llm::eval::{gate, placeholder_floors, GateDecision, PerVerbAccuracy};
use kairostime_tauri::llm::openai_compat::OpenAiCompatBackend;
use kairostime_tauri::llm::stub::StubBackend;

/// How the portable report artifact is serialized (D-19).
#[derive(Debug, Clone, Copy, ValueEnum)]
enum OutputFormat {
    /// Pretty-printed JSON (the whole Report as one object).
    Json,
    /// One ReportRow JSON object per line (streaming / append-friendly).
    Jsonl,
}

/// Replay the structured verbs per {model, backend, hardware}, score them against
/// the gold, run the adoption gate, and emit a table + portable report.
#[derive(Debug, Parser)]
#[command(name = "eval", about = "Kairostime model-harness eval / benchmark (D-19, MODEL-02)")]
struct Cli {
    /// Run model-free against the StubBackend (no network, no model) — the offline
    /// dry run. Without this the CLI uses the config-selected OpenAiCompatBackend.
    #[arg(long)]
    stub: bool,

    /// Where to write the portable JSON/JSONL report artifact.
    #[arg(long)]
    output: PathBuf,

    /// The serialization for the `--output` artifact.
    #[arg(long, value_enum, default_value_t = OutputFormat::Json)]
    format: OutputFormat,

    /// A label for the hardware this run executed on (Pitfall 6 — the cross-hardware
    /// row dimension). Free-text, e.g. `m3-max`, `cuda-4090`.
    #[arg(long, default_value = "unknown-hardware")]
    hardware: String,
}

/// Per-verb tallies aggregated across the gold set for one backend run.
#[derive(Default)]
struct VerbTally {
    calls: usize,
    valid: usize,
    correct_fields: usize,
    total_fields: usize,
    latency_ms_sum: f64,
}

impl VerbTally {
    fn latency_ms(&self) -> f64 {
        if self.calls == 0 {
            0.0
        } else {
            self.latency_ms_sum / self.calls as f64
        }
    }
    fn parse_validity(&self) -> f64 {
        if self.calls == 0 {
            0.0
        } else {
            self.valid as f64 / self.calls as f64
        }
    }
    fn value_accuracy(&self) -> f64 {
        if self.total_fields == 0 {
            0.0
        } else {
            self.correct_fields as f64 / self.total_fields as f64
        }
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    // Backend identity is pure config (MODEL-01): the stub is the offline dry run,
    // otherwise the config-selected OpenAiCompatBackend. Both are the SAME trait.
    let cfg = LlmConfig::localhost_default();
    let (backend, model_label, backend_label): (Box<dyn LlmBackend>, String, String) = if cli.stub {
        // Canned, model-free outputs aligned with the gold so the dry run exercises
        // the full pipeline (replay → score → gate → report) offline.
        let stub = StubBackend::new(
            ParseOut {
                kind: "task".to_string(),
                defer_until: None,
                project_id: None,
            },
            RouteOut {
                classification: "next_action".to_string(),
                targets: vec![],
            },
            Availability::Reachable,
        );
        (Box::new(stub), "stub".to_string(), "stub".to_string())
    } else {
        let backend = OpenAiCompatBackend::new(cfg.generate.clone());
        (
            Box::new(backend),
            cfg.generate.model.clone(),
            format!("openai-compat@{}", cfg.generate.base_url),
        )
    };

    // Replay each verb across its gold set, timing every call with Instant.
    let mut parse_tally = VerbTally::default();
    for g in load_parse_gold()? {
        parse_tally.calls += 1;
        let t0 = Instant::now();
        let result = backend.parse(&g.input).await;
        parse_tally.latency_ms_sum += t0.elapsed().as_secs_f64() * 1000.0;
        if let Ok(out) = result {
            parse_tally.valid += 1;
            let scores = score_parse(&out, &g);
            parse_tally.correct_fields += scores.iter().filter(|s| s.correct).count();
            parse_tally.total_fields += scores.len();
        }
    }

    let mut route_tally = VerbTally::default();
    for g in load_route_gold()? {
        route_tally.calls += 1;
        let t0 = Instant::now();
        let result = backend.clarify_route(&g.input).await;
        route_tally.latency_ms_sum += t0.elapsed().as_secs_f64() * 1000.0;
        if let Ok(out) = result {
            route_tally.valid += 1;
            let scores = score_route(&out, &g);
            route_tally.correct_fields += scores.iter().filter(|s| s.correct).count();
            route_tally.total_fields += scores.len();
        }
    }

    // Build the Report — one row per {model, backend, hardware} × verb (D-19).
    let row_for = |verb: &str, t: &VerbTally| ReportRow {
        model: model_label.clone(),
        backend: backend_label.clone(),
        hardware: cli.hardware.clone(),
        verb: verb.to_string(),
        latency_ms: t.latency_ms(),
        parse_validity: t.parse_validity(),
        value_accuracy: t.value_accuracy(),
        // Peak-memory / ttft are not measurable in the model-free dry run; a live
        // run on real hardware (Plan 06) populates them.
        peak_memory_mb: None,
        time_to_first_token_ms: None,
    };
    let report = Report {
        generated_at: now_iso8601(),
        rows: vec![
            row_for("parse", &parse_tally),
            row_for("clarify_route", &route_tally),
        ],
    };

    // Emit the human table (stdout) — operator output (D-19).
    print!("{}", report.to_table());

    // Run the adoption gate (D-14): this candidate vs itself-as-incumbent is a
    // degenerate no-regression baseline for the dry run; Plan 06 supplies a real
    // incumbent and the measured floors. The point proven here is that the CLI
    // ORCHESTRATES the gate model-free.
    let candidate: PerVerbAccuracy = report
        .rows
        .iter()
        .map(|r| (r.verb.clone(), r.value_accuracy))
        .collect();
    let incumbent = candidate.clone();
    let decision = gate(&candidate, &incumbent, &placeholder_floors());
    match &decision {
        GateDecision::Adopt => println!("\ngate: ADOPT (clears floor + no regression on every verb)"),
        GateDecision::Reject { reasons } => {
            println!("\ngate: REJECT");
            for r in reasons {
                println!("  - {r}");
            }
        }
    }

    // Write the portable artifact (D-19).
    let serialized = match cli.format {
        OutputFormat::Json => report.to_json()?,
        OutputFormat::Jsonl => report.to_jsonl()?,
    };
    std::fs::write(&cli.output, serialized)?;
    println!("\nwrote report to {}", cli.output.display());

    Ok(())
}

/// A minimal ISO-8601 UTC timestamp for the report provenance, without pulling a
/// formatting dependency (chrono is already in the tree).
fn now_iso8601() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}
