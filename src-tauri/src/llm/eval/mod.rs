//! Operator-facing benchmark + adoption gate (D-14/D-19).
//!
//! This root owns the eval module tree (declared up front by `llm/mod.rs` so this
//! plan fills the bodies WITHOUT editing any `mod.rs`). It holds the ADOPTION GATE
//! (D-14): the pure decision logic that says whether a candidate {model, backend,
//! hardware} may replace the incumbent default. The eval runner that drives the
//! gate is operator-facing — a separate `bin/eval.rs` CLI subcommand, NEVER part of
//! the Tauri command surface (D-18 / T-01-11).
//!
//! The gate is a HARD per-verb floor AND no-regression vs the incumbent (D-14): a
//! candidate is adopted ONLY if, for EVERY verb, it clears the absolute accuracy
//! floor for that verb AND does not score below the incumbent on that verb. A weak
//! model that wins on parse-rate but loses value-accuracy on any verb is REJECTED
//! (T-01-12). The floor VALUES are deliberately PLACEHOLDERS here — they are set
//! from the MEASURED incumbent baseline in Plan 06 (Open Question 3: floors are
//! derived from a real run, never guessed). This module proves the gate LOGIC
//! model-free; Plan 06 supplies the concrete numbers and the live run.

use std::collections::BTreeMap;

pub mod fixtures;
pub mod score;
pub mod report;

/// The verbs the eval covers (D-11). A code-owned constant set mirroring
/// `harness/tickler.rs`'s `SOFT_TICKLER_KINDS`: the gate iterates these and the
/// floor table is keyed by them, so adding a verb is one edit here + one floor entry.
pub const EVAL_VERBS: &[&str] = &["parse", "clarify_route"];

/// PLACEHOLDER per-verb value-accuracy floors (D-14, Open Question 3).
///
/// These are NOT real thresholds — they are deliberately conservative placeholders
/// so the gate LOGIC is exercisable model-free. The REAL floors are set in Plan 06,
/// which runs the incumbent default against the gold, MEASURES its per-verb
/// value-accuracy, and writes the baseline-derived floors here. Until then a `0.0`
/// floor means "floor not yet calibrated" — the no-regression half of the gate still
/// bites against the incumbent, but the absolute floor is inert.
///
/// baseline / Plan 06: replace the `0.0` placeholders with the measured incumbent
/// per-verb value-accuracy floors before the first live adoption decision.
pub const PLACEHOLDER_FLOORS: &[(&str, f64)] = &[
    // baseline-set-in-Plan-06: measured floor for the parse verb.
    ("parse", 0.0),
    // baseline-set-in-Plan-06: measured floor for the clarify_route verb.
    ("clarify_route", 0.0),
];

/// Per-verb value-accuracy for one {model, backend, hardware} (the scorer's
/// `value_accuracy` aggregated per verb). Keyed by verb name so the gate can match
/// candidate↔incumbent↔floor verb-for-verb. A `BTreeMap` keeps the keys ordered for
/// deterministic iteration / reporting.
pub type PerVerbAccuracy = BTreeMap<String, f64>;

/// Per-verb absolute floor table (D-14). Same shape/keys as [`PerVerbAccuracy`].
pub type PerVerbFloor = BTreeMap<String, f64>;

/// Build a [`PerVerbFloor`] from the code-owned [`PLACEHOLDER_FLOORS`] table.
/// Plan 06 replaces the placeholder values with the measured baseline.
pub fn placeholder_floors() -> PerVerbFloor {
    PLACEHOLDER_FLOORS
        .iter()
        .map(|(verb, floor)| (verb.to_string(), *floor))
        .collect()
}

/// The adoption gate verdict (D-14). `Adopt` only when EVERY verb clears its floor
/// AND does not regress vs the incumbent; otherwise `Reject` carrying one
/// human-readable reason per failing verb (so the operator sees exactly why).
#[derive(Debug, Clone, PartialEq)]
pub enum GateDecision {
    /// The candidate cleared the floor AND matched-or-beat the incumbent on every verb.
    Adopt,
    /// The candidate failed on at least one verb; `reasons` names each failure.
    Reject { reasons: Vec<String> },
}

/// The adoption gate (D-14, T-01-12): a PURE function over per-verb accuracies.
///
/// Returns [`GateDecision::Adopt`] ONLY when, for EVERY verb the candidate reports,
///   * `candidate[verb] >= floor[verb]` (clears the absolute floor), AND
///   * `candidate[verb] >= incumbent[verb]` (no regression vs the incumbent).
///
/// Returns [`GateDecision::Reject`] if ANY verb is below its floor OR regresses below
/// the incumbent — one reason per failing verb. A verb missing from the floor table
/// is treated as floor `0.0` (uncalibrated — Plan 06 sets it); a verb missing from
/// the incumbent is treated as incumbent `0.0` (no prior baseline = nothing to
/// regress against). This is the half-the-gate-is-real-now property: even with
/// placeholder floors, the no-regression check still bites.
pub fn gate(
    candidate: &PerVerbAccuracy,
    incumbent: &PerVerbAccuracy,
    floors: &PerVerbFloor,
) -> GateDecision {
    let mut reasons = Vec::new();
    for (verb, &cand_acc) in candidate {
        let floor = floors.get(verb).copied().unwrap_or(0.0);
        let inc_acc = incumbent.get(verb).copied().unwrap_or(0.0);

        if cand_acc < floor {
            reasons.push(format!(
                "verb '{verb}': value-accuracy {cand_acc:.4} is below the floor {floor:.4}"
            ));
        }
        if cand_acc < inc_acc {
            reasons.push(format!(
                "verb '{verb}': value-accuracy {cand_acc:.4} regresses below the incumbent {inc_acc:.4}"
            ));
        }
    }
    if reasons.is_empty() {
        GateDecision::Adopt
    } else {
        GateDecision::Reject { reasons }
    }
}

// Tests at the file's top level (NOT a nested mod) so the path is exactly
// `llm::eval::gate_floor_and_no_regression`, matching the plan's filter string as a
// contiguous substring. Model-free: the gate is pure logic over plain maps.
#[cfg(test)]
fn acc(pairs: &[(&str, f64)]) -> PerVerbAccuracy {
    pairs.iter().map(|(v, a)| (v.to_string(), *a)).collect()
}

/// The gate adopts ONLY when EVERY verb clears its floor AND does not regress vs the
/// incumbent (D-14). All four cases are covered: below floor; regresses below
/// incumbent; clears both (adopt); clears the floor but regresses (reject).
#[cfg(test)]
#[test]
fn gate_floor_and_no_regression() {
    // Real (non-placeholder) floors so the floor half of the gate bites in tests.
    let floors: PerVerbFloor = acc(&[("parse", 0.80), ("clarify_route", 0.70)]);
    let incumbent = acc(&[("parse", 0.85), ("clarify_route", 0.75)]);

    // Case 1 — BELOW FLOOR: parse 0.70 < floor 0.80 → reject.
    let below_floor = acc(&[("parse", 0.70), ("clarify_route", 0.90)]);
    match gate(&below_floor, &incumbent, &floors) {
        GateDecision::Reject { reasons } => {
            assert!(reasons.iter().any(|r| r.contains("parse") && r.contains("below the floor")));
        }
        d => panic!("expected Reject (below floor), got {d:?}"),
    }

    // Case 2 — REGRESSES: parse 0.82 >= floor 0.80 but < incumbent 0.85 → reject.
    let regresses = acc(&[("parse", 0.82), ("clarify_route", 0.90)]);
    match gate(&regresses, &incumbent, &floors) {
        GateDecision::Reject { reasons } => {
            assert!(reasons.iter().any(|r| r.contains("parse") && r.contains("regresses")));
        }
        d => panic!("expected Reject (regression), got {d:?}"),
    }

    // Case 3 — CLEARS BOTH: every verb >= floor AND >= incumbent → adopt.
    let clears_both = acc(&[("parse", 0.90), ("clarify_route", 0.80)]);
    assert_eq!(
        gate(&clears_both, &incumbent, &floors),
        GateDecision::Adopt,
        "clearing floor AND no-regression on every verb must adopt"
    );

    // Case 4 — CLEARS FLOOR BUT REGRESSES: clarify_route 0.72 >= floor 0.70 but
    // < incumbent 0.75 → reject even though parse improves (any-verb regression rejects).
    let clears_floor_but_regresses = acc(&[("parse", 0.95), ("clarify_route", 0.72)]);
    match gate(&clears_floor_but_regresses, &incumbent, &floors) {
        GateDecision::Reject { reasons } => {
            assert!(
                reasons.iter().any(|r| r.contains("clarify_route") && r.contains("regresses")),
                "clears-floor-but-regresses must reject on the regressing verb"
            );
        }
        d => panic!("expected Reject (clears floor but regresses), got {d:?}"),
    }

    // The placeholder floor table exists and is keyed by the eval verbs (Plan 06 sets
    // the real values); used here only to prove the seam, not the threshold.
    let placeholders = placeholder_floors();
    assert!(placeholders.contains_key("parse") && placeholders.contains_key("clarify_route"));
}
