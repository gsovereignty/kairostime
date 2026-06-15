//! Field-level value-accuracy scorer with normalization (D-13, Pitfall 1).
//!
//! This is the GOLD of the phase. The gate (Plan 04) measures whether the parser
//! produced the RIGHT VALUE — right date, right link, right classification — NOT
//! whether it produced syntactically-valid JSON (parse rate). A structurally-valid
//! output with a wrong day or wrong classification scores INCORRECT (T-01-05).
//!
//! Every comparison NORMALIZES before checking equality (D-13):
//!   * `defer_until` — parsed to a [`chrono::NaiveDate`] and compared by CALENDAR
//!     DAY, so two different string forms of the same day score correct and a wrong
//!     day scores incorrect (ISO-date equality, never string equality). An
//!     unparseable date on either side is, conservatively, a non-match.
//!   * `project_id` — link equality after trimming (a resolved link vs none).
//!   * `kind` — classification match after case/space normalization (enum match).
//!
//! All helpers are pure and unit-tested like `harness/tickler.rs`'s deterministic
//! date logic — no model, no network, no clock dependency (the anchor is the gold's
//! own `today`, but resolution already happened when the gold was authored; the
//! scorer compares resolved values).

use chrono::NaiveDate;

use crate::llm::backend::{ParseOut, RouteOut};
use crate::llm::eval::fixtures::{ParseGold, RouteGold};

/// One field's correctness verdict against the gold (RESEARCH Pattern 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldScore {
    /// The value-bearing field this verdict is for (`"defer_until"`, `"project_id"`,
    /// `"kind"`).
    pub field: &'static str,
    /// Whether the output's NORMALIZED value matches the gold's (value, not string).
    pub correct: bool,
}

/// Score a parse output against its gold record FIELD-BY-FIELD with normalization
/// (D-13). Returns exactly one [`FieldScore`] per value-bearing field; per-field
/// independence holds (a wrong `kind` does not flip `defer_until`'s verdict).
pub fn score_parse(out: &ParseOut, gold: &ParseGold) -> Vec<FieldScore> {
    vec![
        FieldScore {
            field: "kind",
            correct: kind_matches(&out.kind, &gold.expected.kind),
        },
        FieldScore {
            field: "defer_until",
            correct: defer_matches(out.defer_until.as_deref(), gold.expected.defer_until.as_deref()),
        },
        FieldScore {
            field: "project_id",
            correct: link_matches(out.project_id.as_deref(), gold.expected.project_id.as_deref()),
        },
    ]
}

/// Overall value accuracy = correct fields / total scored fields (RESEARCH Pattern
/// 3). The Plan 04 adoption gate consumes this per-verb floor. Returns 0.0 for an
/// empty score set (no fields scored = no accuracy claim).
pub fn value_accuracy(scores: &[FieldScore]) -> f64 {
    if scores.is_empty() {
        return 0.0;
    }
    let correct = scores.iter().filter(|s| s.correct).count();
    correct as f64 / scores.len() as f64
}

/// Score a clarify_route output against its gold record FIELD-BY-FIELD with
/// normalization (D-13), mirroring [`score_parse`]. Returns one [`FieldScore`] per
/// value-bearing field of [`RouteOut`]: `classification` (enum match, reusing the
/// same case/space normalization as `kind`) and `targets` (resolved-link-set match,
/// order-independent after trimming). Measures VALUE (the right route, the right
/// resolved links) not parse rate — a structurally-valid but wrongly-classified
/// route scores INCORRECT (T-01-12). `value_accuracy` consumes the result for the
/// per-verb gate floor.
pub fn score_route(out: &RouteOut, gold: &RouteGold) -> Vec<FieldScore> {
    vec![
        FieldScore {
            field: "classification",
            // Classification is a GTD-list enum — reuse the same normalization as
            // `kind` (case-insensitive after trim) so surface form never decides it.
            correct: kind_matches(&out.classification, &gold.expected.classification),
        },
        FieldScore {
            field: "targets",
            correct: targets_match(&out.targets, &gold.expected.targets),
        },
    ]
}

/// Classification enum match, normalized: case-insensitive after trimming so
/// `"Task"` / `"task "` match `"task"` (D-13 classification normalization). Also
/// the normalization `score_route` reuses for the GTD `classification` enum.
fn kind_matches(out: &str, gold: &str) -> bool {
    out.trim().eq_ignore_ascii_case(gold.trim())
}

/// Resolved-target-set match, normalized (D-13): compare the two target lists as
/// SETS (order-independent), each id trimmed before comparison. Two routes that
/// resolved the same links in a different order match; a missing or extra link does
/// not. An empty list on both sides matches (no links resolved either side) — value
/// (which links) not surface order.
fn targets_match(out: &[String], gold: &[String]) -> bool {
    let mut o: Vec<&str> = out.iter().map(|s| s.trim()).collect();
    let mut g: Vec<&str> = gold.iter().map(|s| s.trim()).collect();
    o.sort_unstable();
    g.sort_unstable();
    o == g
}

/// Deferral match by CALENDAR DAY, not string (D-13 ISO-date equality, Pitfall 1):
///   * both `None` → match (no deferral on either side).
///   * one `None`, other `Some` → mismatch.
///   * both `Some` → parse each as an ISO `NaiveDate` and compare the day; two
///     different string forms of the same day match, a wrong day does not. An
///     unparseable date (on either side) is conservatively a non-match.
fn defer_matches(out: Option<&str>, gold: Option<&str>) -> bool {
    match (out, gold) {
        (None, None) => true,
        (Some(o), Some(g)) => match (parse_iso_date(o), parse_iso_date(g)) {
            (Some(od), Some(gd)) => od == gd,
            _ => false,
        },
        _ => false,
    }
}

/// Project-link equality after trimming: both `None` → match; both `Some` and equal
/// after trim → match; otherwise mismatch. The link is a resolved id, compared
/// as-is (no enum) — Pitfall 1 keeps it a reasoned free-text link.
fn link_matches(out: Option<&str>, gold: Option<&str>) -> bool {
    match (out, gold) {
        (None, None) => true,
        (Some(o), Some(g)) => o.trim() == g.trim(),
        _ => false,
    }
}

/// Parse an ISO-8601 calendar date (`YYYY-MM-DD`) to a [`NaiveDate`]; `None` if it
/// is not a valid ISO date. This is the normalization seam — comparing days, not
/// strings, is what makes the gate measure VALUE not surface form.
fn parse_iso_date(s: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(s.trim(), "%Y-%m-%d").ok()
}

// Tests placed at the file's top level (NOT a nested mod) so paths are exactly
// `llm::eval::value_accuracy_field_level` / `llm::eval::score_counts_per_field`,
// matching the VALIDATION filter strings as contiguous substrings.
#[cfg(test)]
fn gold_with(input: &str, kind: &str, defer: Option<&str>, project: Option<&str>) -> ParseGold {
    ParseGold {
        input: input.to_string(),
        today: "2026-06-15".to_string(),
        expected: ParseOut {
            kind: kind.to_string(),
            defer_until: defer.map(|s| s.to_string()),
            project_id: project.map(|s| s.to_string()),
        },
    }
}

#[cfg(test)]
fn out_with(kind: &str, defer: Option<&str>, project: Option<&str>) -> ParseOut {
    ParseOut {
        kind: kind.to_string(),
        defer_until: defer.map(|s| s.to_string()),
        project_id: project.map(|s| s.to_string()),
    }
}

/// VALUE not STRING: a `defer_until` that is the SAME calendar day as gold (here in
/// a zero-padded vs the gold's already-ISO form, both resolving to 2026-06-22)
/// scores CORRECT via normalized date equality; a WRONG day scores INCORRECT.
#[cfg(test)]
#[test]
fn value_accuracy_field_level() {
    let gold = gold_with("follow up next Monday", "task", Some("2026-06-22"), None);

    // Same calendar day, a different (still-ISO) surface form → date equality holds.
    let same_day = out_with("task", Some("2026-06-22"), None);
    let scores = score_parse(&same_day, &gold);
    let defer = scores.iter().find(|s| s.field == "defer_until").unwrap();
    assert!(defer.correct, "same-day defer must score correct (value, not string)");

    // A genuinely different surface form of the SAME day (leading/trailing space)
    // still normalizes to the same NaiveDate → correct.
    let spaced = out_with("task", Some(" 2026-06-22 "), None);
    let defer2 = score_parse(&spaced, &gold)
        .into_iter()
        .find(|s| s.field == "defer_until")
        .unwrap();
    assert!(defer2.correct, "whitespace-different same-day must normalize to correct");

    // Wrong day → incorrect.
    let wrong_day = out_with("task", Some("2026-06-23"), None);
    let defer3 = score_parse(&wrong_day, &gold)
        .into_iter()
        .find(|s| s.field == "defer_until")
        .unwrap();
    assert!(!defer3.correct, "a wrong day must score incorrect");
}

/// One FieldScore per value-bearing field; a fully-correct output scores all-correct
/// (value_accuracy == 1.0); a wrong classification flips `kind` INCORRECT while
/// `defer_until`/`project_id` stay correct (per-field independence, D-13).
#[cfg(test)]
#[test]
fn score_counts_per_field() {
    let gold = gold_with("ship the launch", "task", Some("2026-06-22"), Some("launch"));

    // Fully correct → all three fields correct, accuracy 1.0.
    let perfect = out_with("task", Some("2026-06-22"), Some("launch"));
    let scores = score_parse(&perfect, &gold);
    assert_eq!(scores.len(), 3, "one FieldScore per value-bearing field");
    assert!(scores.iter().all(|s| s.correct), "perfect output all-correct");
    assert_eq!(value_accuracy(&scores), 1.0);

    // Wrong classification only → kind incorrect, the other two still correct.
    let wrong_kind = out_with("note", Some("2026-06-22"), Some("launch"));
    let scores = score_parse(&wrong_kind, &gold);
    let kind = scores.iter().find(|s| s.field == "kind").unwrap();
    let defer = scores.iter().find(|s| s.field == "defer_until").unwrap();
    let proj = scores.iter().find(|s| s.field == "project_id").unwrap();
    assert!(!kind.correct, "wrong classification scores kind incorrect");
    assert!(defer.correct && proj.correct, "per-field independence: others unaffected");
    assert!((value_accuracy(&scores) - 2.0 / 3.0).abs() < 1e-9, "2 of 3 correct");
}

#[cfg(test)]
fn route_gold_with(input: &str, classification: &str, targets: &[&str]) -> RouteGold {
    RouteGold {
        input: input.to_string(),
        expected: RouteOut {
            classification: classification.to_string(),
            targets: targets.iter().map(|s| s.to_string()).collect(),
        },
    }
}

#[cfg(test)]
fn route_out_with(classification: &str, targets: &[&str]) -> RouteOut {
    RouteOut {
        classification: classification.to_string(),
        targets: targets.iter().map(|s| s.to_string()).collect(),
    }
}

/// VALUE not PARSE-RATE for the route verb (T-01-12): score_route compares RouteOut
/// to gold field-by-field with normalization. The classification matches by enum
/// (case/space-insensitive); the targets match as a SET (order-independent, trimmed).
/// A wrong classification flips `classification` INCORRECT while `targets` stays
/// correct (per-field independence); a wrong/missing target flips `targets`.
#[cfg(test)]
#[test]
fn route_value_accuracy_field_level() {
    let gold = route_gold_with("draft the launch onboarding email", "next_action", &["launch"]);

    // Fully correct — classification enum match, target-set match → accuracy 1.0.
    let perfect = route_out_with("next_action", &["launch"]);
    let scores = score_route(&perfect, &gold);
    assert_eq!(scores.len(), 2, "one FieldScore per value-bearing route field");
    assert!(scores.iter().all(|s| s.correct), "perfect route all-correct");
    assert_eq!(value_accuracy(&scores), 1.0);

    // Classification differs only in case/space → still correct (enum normalization,
    // value not surface form).
    let cased = route_out_with(" Next_Action ", &["launch"]);
    let cls = score_route(&cased, &gold)
        .into_iter()
        .find(|s| s.field == "classification")
        .unwrap();
    assert!(cls.correct, "case/space-different classification must normalize to correct");

    // Targets in a different order, trimmed → set match still holds.
    let two_gold = route_gold_with("ship it", "project", &["launch", "infra"]);
    let reordered = route_out_with("project", &[" infra ", "launch"]);
    let tgt = score_route(&reordered, &two_gold)
        .into_iter()
        .find(|s| s.field == "targets")
        .unwrap();
    assert!(tgt.correct, "reordered+trimmed targets must match as a set (value, not order)");

    // Wrong classification only → classification incorrect, targets still correct.
    let wrong_class = route_out_with("someday", &["launch"]);
    let scores = score_route(&wrong_class, &gold);
    let cls = scores.iter().find(|s| s.field == "classification").unwrap();
    let tgt = scores.iter().find(|s| s.field == "targets").unwrap();
    assert!(!cls.correct, "wrong classification scores incorrect");
    assert!(tgt.correct, "per-field independence: targets unaffected");
    assert_eq!(value_accuracy(&scores), 0.5, "1 of 2 correct");

    // A missing resolved target → targets incorrect (value: which links matters).
    let missing_target = route_out_with("next_action", &[]);
    let tgt = score_route(&missing_target, &gold)
        .into_iter()
        .find(|s| s.field == "targets")
        .unwrap();
    assert!(!tgt.correct, "a missing resolved target scores targets incorrect");
}
