//! Gold-fixture loader (version-controlled, inspectable JSONL) — D-12.
//!
//! The parse gold is a hand-authored, model-free-to-maintain JSONL of
//! `input → expected ParseOut` records (plus a `today` ISO anchor so relative-date
//! inputs like "follow up next Monday" resolve deterministically in the scorer).
//! It is embedded via `include_str!` (mirroring `store/mod.rs`'s migration
//! embedding) so loading is CI-deterministic and needs no runtime file path.
//!
//! Loading fails LOUDLY on any malformed line (no silent skip): a corrupt gold
//! fixture must turn the eval red, never quietly shrink the scored set (D-12 trust).

use serde::{Deserialize, Serialize};

use crate::llm::backend::{ParseOut, RouteOut};

/// The embedded parse gold JSONL (one JSON object per line). Lives at
/// `src-tauri/eval/parse.gold.jsonl`; embedded so it ships with the binary and the
/// eval is reproducible without a working-directory assumption.
const PARSE_GOLD_JSONL: &str = include_str!("../../../eval/parse.gold.jsonl");

/// The embedded clarify_route gold JSONL (one JSON object per line). Lives at
/// `src-tauri/eval/clarify_route.gold.jsonl`; embedded like the parse gold so the
/// route eval is CI-deterministic with no working-directory assumption.
const ROUTE_GOLD_JSONL: &str = include_str!("../../../eval/clarify_route.gold.jsonl");

/// One hand-authored gold record: a raw capture `input`, the `today` ISO anchor it
/// was authored against (so relative-date phrasing resolves deterministically), and
/// the `expected` structured [`ParseOut`] the parser should produce.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParseGold {
    /// The raw capture text fed to the parse verb.
    pub input: String,
    /// The ISO-8601 anchor date relative-phrasing in `input` resolves against.
    pub today: String,
    /// The structured output the parser is expected to produce for `input`.
    pub expected: ParseOut,
}

/// Load the embedded parse gold JSONL into a `Vec<ParseGold>`.
///
/// Parses one record per non-empty (whitespace-trimmed) line, erroring on the FIRST
/// malformed line with its 1-based line number (no silent skip — D-12 trust). Blank
/// lines are skipped (they carry no record), not treated as errors.
pub fn load_parse_gold() -> anyhow::Result<Vec<ParseGold>> {
    let mut out = Vec::new();
    for (idx, line) in PARSE_GOLD_JSONL.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let record: ParseGold = serde_json::from_str(trimmed).map_err(|e| {
            anyhow::anyhow!("malformed parse gold at line {}: {e}", idx + 1)
        })?;
        out.push(record);
    }
    Ok(out)
}

/// One hand-authored clarify_route gold record: a raw capture `input` and the
/// `expected` structured [`RouteOut`] the router should produce (the GTD
/// classification + any resolved link targets). Mirrors [`ParseGold`]; the route
/// verb carries no `today` anchor because routing is not date-relative.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RouteGold {
    /// The raw capture text fed to the clarify_route verb.
    pub input: String,
    /// The structured route the verb is expected to produce for `input`.
    pub expected: RouteOut,
}

/// Load the embedded clarify_route gold JSONL into a `Vec<RouteGold>`.
///
/// Mirrors [`load_parse_gold`]: parses one record per non-empty line, erroring on
/// the FIRST malformed line with its 1-based line number (no silent skip — D-12
/// trust). Blank lines are skipped (they carry no record), not treated as errors.
pub fn load_route_gold() -> anyhow::Result<Vec<RouteGold>> {
    let mut out = Vec::new();
    for (idx, line) in ROUTE_GOLD_JSONL.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let record: RouteGold = serde_json::from_str(trimmed).map_err(|e| {
            anyhow::anyhow!("malformed route gold at line {}: {e}", idx + 1)
        })?;
        out.push(record);
    }
    Ok(out)
}

// Placed at the file's top level (NOT a nested mod) so the test path is exactly
// `llm::eval::fixtures::gold_loads_and_parses`, matching the VALIDATION filter
// string as a contiguous substring (a `mod fixtures { ... }` would double the
// segment to `fixtures::fixtures::` and break the filter).
/// The parse gold loads into `Vec<ParseGold>` with a small-but-trustworthy set;
/// every entry has a non-empty `input` and a `today` anchor, and a malformed
/// line fails loudly (no silent skip) — D-12.
#[cfg(test)]
#[test]
fn gold_loads_and_parses() {
    let gold = load_parse_gold().expect("parse gold loads");
    assert!(
        gold.len() >= 8,
        "gold must be small but trustworthy (>= 8), got {}",
        gold.len()
    );
    for g in &gold {
        assert!(!g.input.trim().is_empty(), "every gold entry has an input");
        assert!(!g.today.trim().is_empty(), "every gold entry has a today anchor");
    }
    // At least one relative-date case the value-accuracy gate must catch.
    assert!(
        gold.iter().any(|g| g.expected.defer_until.is_some()),
        "gold must include at least one resolved-deferral case"
    );

    // A malformed line fails loudly — proven on a parse of an inline bad record
    // (the loader's per-line from_str is the same path).
    let bad: anyhow::Result<ParseGold> =
        serde_json::from_str::<ParseGold>("{ not json }").map_err(Into::into);
    assert!(bad.is_err(), "a malformed gold line must fail loudly, not be skipped");
}
