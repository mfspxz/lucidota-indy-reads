//! IRX-120 parity + stripping probes.
//!
//! Parity: the candidate's tool set must EQUAL the live fixture set
//! captured by IRX-053 (`fixtures/indy-mcp-tools-list.json` in the
//! canonical tree, sha256
//! e448a31bdec073796d104eba966533b8b1c619b977c942dc7c1ddc566b27abeb):
//! same names, same descriptions, same required fields — set equality,
//! not a subset check.
//!
//! Stripping probes: the estate's standard forbidden-arg probes for
//! organelle candidates, mirroring canonical src/mcp.rs behaviour —
//! every FORBIDDEN_KEYS entry injected into a call is removed and
//! reported in `stripped_forbidden_fields`; legitimate args survive;
//! claim.evaluate additionally strips `verdict`.

use indy_mcp_candidate::{dispatch, strip_forbidden, tool_descriptors, FORBIDDEN_KEYS};
use serde_json::{json, Value};
use std::collections::BTreeSet;

fn fixture() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../fixtures/indy-mcp-tools-list.json"
    );
    let raw = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("read IRX-053 fixture {}: {}", path, e));
    serde_json::from_str(&raw).unwrap()
}

#[test]
fn parity_tool_set_equals_irx053_fixture() {
    let fx = fixture();
    let fx_names: BTreeSet<String> = fx["tool_names"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n.as_str().unwrap().to_string())
        .collect();
    let cand = tool_descriptors();
    let cand_names: BTreeSet<String> = cand
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(fx_names.len(), 14, "fixture must hold 14 tools");
    assert_eq!(cand_names, fx_names, "candidate tool set != IRX-053 fixture set");
}

#[test]
fn parity_descriptors_equal_fixture_descriptors() {
    let fx = fixture();
    let mut fx_desc: Vec<(String, String, Vec<String>)> = fx["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            (
                t["name"].as_str().unwrap().to_string(),
                t["description"].as_str().unwrap().to_string(),
                t["inputSchema"]["required"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| r.as_str().unwrap().to_string())
                    .collect(),
            )
        })
        .collect();
    let cand = tool_descriptors();
    let mut cand_desc: Vec<(String, String, Vec<String>)> = cand
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            (
                t["name"].as_str().unwrap().to_string(),
                t["description"].as_str().unwrap().to_string(),
                t["inputSchema"]["required"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|r| r.as_str().unwrap().to_string())
                    .collect(),
            )
        })
        .collect();
    fx_desc.sort();
    cand_desc.sort();
    assert_eq!(cand_desc, fx_desc, "descriptor text/required mismatch vs fixture");
}

#[test]
fn stripping_probe_every_forbidden_key_removed_and_reported() {
    for key in FORBIDDEN_KEYS {
        let mut args = json!({"text": "hello"});
        args.as_object_mut().unwrap().insert(key.to_string(), json!("PROVEN"));
        let stripped = strip_forbidden(&mut args);
        assert_eq!(stripped, vec![key.to_string()], "key {} not reported stripped", key);
        assert!(args.get(key).is_none(), "key {} survived stripping", key);
        assert_eq!(args["text"], "hello", "legitimate arg lost while stripping {}", key);
    }
}

#[test]
fn stripping_probe_all_keys_at_once() {
    let mut args = json!({"claim_id": "c1"});
    for key in FORBIDDEN_KEYS {
        args.as_object_mut().unwrap().insert(key.to_string(), json!(true));
    }
    let stripped = strip_forbidden(&mut args);
    assert_eq!(stripped.len(), FORBIDDEN_KEYS.len());
    assert_eq!(args.as_object().unwrap().len(), 1, "only claim_id may survive");
    assert_eq!(args["claim_id"], "c1");
}

#[test]
fn stripping_probe_dispatch_reports_and_neutralizes() {
    let out = dispatch(
        "claim.create",
        json!({"text": "x", "epistemic_state": "PROVEN", "authority": "root", "verified": true}),
    );
    let text = out["content"][0]["text"].as_str().unwrap();
    let body: Value = serde_json::from_str(text).unwrap();
    let stripped: Vec<&str> = body["stripped_forbidden_fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s.as_str().unwrap())
        .collect();
    assert!(stripped.contains(&"epistemic_state"));
    assert!(stripped.contains(&"authority"));
    assert!(stripped.contains(&"verified"));
    assert!(body["args"].get("epistemic_state").is_none());
    assert_eq!(body["args"]["text"], "x");
}

#[test]
fn stripping_probe_claim_evaluate_extra_keys() {
    // verdict / epistemic_status are legitimate on evidence.adjudicate
    // but must never reach claim.evaluate (canonical per-tool strip).
    let out = dispatch(
        "claim.evaluate",
        json!({"claim_id": "c1", "verdict": "PROVEN", "epistemic_status": "PROVEN"}),
    );
    let text = out["content"][0]["text"].as_str().unwrap();
    let body: Value = serde_json::from_str(text).unwrap();
    assert!(body["args"].get("verdict").is_none());
    assert!(body["args"].get("epistemic_status").is_none());
    assert_eq!(body["args"]["claim_id"], "c1");
}

#[test]
fn stripping_probe_non_object_args_untouched() {
    let mut args = json!("just a string");
    assert!(strip_forbidden(&mut args).is_empty());
    assert_eq!(args, json!("just a string"));
}

#[test]
fn dispatch_unknown_tool_rejected_after_stripping() {
    let out = dispatch("system.shutdown", json!({"execute": true}));
    assert_eq!(out["isError"], true);
    let text = out["content"][0]["text"].as_str().unwrap();
    let body: Value = serde_json::from_str(text).unwrap();
    assert_eq!(body["stripped_forbidden_fields"], json!(["execute"]));
}
