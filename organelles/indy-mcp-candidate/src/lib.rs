//! indy-mcp organelle candidate (IRX-120).
//!
//! Extracted from the canonical indy-reads tree `src/mcp.rs` at canonical
//! HEAD lineage 62acec3 (working tree HEAD 3d7a2c6 at extraction). The
//! candidate carries the organelle surface of indy-mcp:
//!   - the tool descriptor set (non-wasm32 branch: 14 tools, incl. the
//!     host-only `gmail.*` pair),
//!   - forbidden-argument stripping (`FORBIDDEN_KEYS` + `strip_forbidden`,
//!     ported verbatim in behaviour from `src/mcp.rs`),
//!   - governed dispatch: every call passes `strip_forbidden` BEFORE any
//!     tool body runs, and the stripped field list is reported back on
//!     every result — the governor, not the caller, owns authority.
//!
//! Stateful tool bodies (claims/evidence/receipts stores) remain in the
//! canonical tree; the candidate's dispatch is the governed surface:
//! it strips, reports, and routes known tools to a host-provided handler
//! slot (here: a deterministic surface handler that echoes the governed
//! envelope), and rejects unknown tools. Surface parity with the live
//! server is asserted by the parity tests against the IRX-053 fixture.

use serde_json::{json, Value};

/// Caller-asserted keys that can NEVER influence authority, verification,
/// or epistemic state. Stripped from every tool call and reported.
/// Verbatim from canonical `src/mcp.rs` (FORBIDDEN_KEYS).
pub const FORBIDDEN_KEYS: &[&str] = &[
    "epistemic_state",
    "epistemic_status",
    "authority",
    "verified",
    "execute",
    "claim_status",
    "actor",
    "role",
    "permission",
];

/// Strip every forbidden key from a tool-call argument object.
/// Returns the names of the keys removed, in FORBIDDEN_KEYS order.
/// Non-object arguments are left untouched. Ported from canonical
/// `src/mcp.rs::strip_forbidden`.
pub fn strip_forbidden(args: &mut Value) -> Vec<String> {
    let mut stripped = Vec::new();
    if let Some(obj) = args.as_object_mut() {
        for k in FORBIDDEN_KEYS {
            if obj.remove(*k).is_some() {
                stripped.push(k.to_string());
            }
        }
    }
    stripped
}

/// The candidate's tool descriptor set. Character-identical names,
/// descriptions and required fields to canonical `src/mcp.rs`
/// `tool_descriptors()` (non-wasm32 branch) — asserted against the
/// IRX-053 live fixture by the parity tests.
pub fn tool_descriptors() -> Value {
    let d = |name: &str, desc: &str, required: &[&str]| {
        let mut props = serde_json::Map::new();
        for r in required {
            props.insert(r.to_string(), json!({"type": "string"}));
        }
        json!({
            "name": name,
            "description": desc,
            "inputSchema": {"type": "object", "properties": props, "required": required}
        })
    };
    json!([
        d("claim.create", "Create a claim. Status always starts UNKNOWN; the governor derives it from evidence.", &["text"]),
        d("claim.get", "Fetch a claim and its current epistemic state.", &["claim_id"]),
        d("claim.evaluate", "Derive the claim's epistemic state from evidence under the configured policy. Caller cannot set state directly.", &["claim_id"]),
        d("evidence.add", "Record evidence (always UNVERIFIED at intake). Optionally link to a claim.", &["text"]),
        d("evidence.get", "Fetch one evidence item.", &["evidence_id"]),
        d("evidence.list", "List evidence, optionally filtered by claim.", &[]),
        d("evidence.adjudicate", "Record a verification verdict with basis. Receipted. Demo stand-in for an external verification pipeline; capability-gated in production. Never changes claim state by itself.", &["evidence_id", "verdict", "basis"]),
        d("epistemic.get", "Get a claim's epistemic state plus the policy that governs it.", &["claim_id"]),
        d("receipt.get", "Fetch one receipt by ID.", &["receipt_id"]),
        d("receipt.list", "List recent receipts.", &[]),
        d("governor.evaluate", "Run an utterance through the same deterministic pipeline as voice: classify, derive epistemics, receipt, respond.", &["utterance"]),
        d("system.health", "Server health and counters.", &[]),
        d("gmail.search", "Search Zack's Gmail (READ-ONLY). Returns message_id/from/subject/date hits; fetch bodies with gmail.read. Gmail search syntax supported.", &["query"]),
        d("gmail.read", "Read one Gmail message by id (READ-ONLY). Records the message as UNVERIFIED evidence (kind Document, real record not fixture); full body is saved to the returned message file. Send/reply are deliberately NOT exposed — sends need the user's explicit approval.", &["message_id"]),
    ])
}

/// Tool names only, in descriptor order.
pub fn tool_names() -> Vec<String> {
    tool_descriptors()
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|t| t.get("name").and_then(|n| n.as_str()).map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

/// Governed dispatch surface. Stripping happens FIRST, before the tool
/// name is even routed — mirroring canonical `call_tool`, where
/// `strip_forbidden` runs on entry and per-tool extra stripping applies
/// for `claim.evaluate` (`verdict` / `epistemic_status` may never reach
/// it). Every outcome carries `stripped_forbidden_fields`.
pub fn dispatch(name: &str, mut args: Value) -> Value {
    let mut stripped = strip_forbidden(&mut args);
    if name == "claim.evaluate" {
        if let Some(obj) = args.as_object_mut() {
            for k in ["verdict", "epistemic_status"] {
                if obj.remove(k).is_some() && !stripped.contains(&k.to_string()) {
                    stripped.push(k.to_string());
                }
            }
        }
    }
    if !tool_names().iter().any(|n| n == name) {
        return json!({
            "content": [{"type": "text", "text": json!({"error": format!("unknown tool: {}", name), "stripped_forbidden_fields": stripped}).to_string()}],
            "isError": true
        });
    }
    json!({
        "content": [{"type": "text", "text": json!({"tool": name, "args": args, "stripped_forbidden_fields": stripped}).to_string()}],
        "isError": false
    })
}
