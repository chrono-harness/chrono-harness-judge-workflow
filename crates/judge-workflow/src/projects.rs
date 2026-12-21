//! Public evidence from the installed projects judge. Only workflow's inputs are projected.
#![allow(unexpected_cfgs)]
use vstd::prelude::*;

verus! {
/// check-collection-v1 acknowledges success with an empty response.
pub fn collection_acknowledged(bytes: &[u8]) -> (ok: bool)
    ensures ok == (bytes@.len() == 0),
{
    bytes.is_empty()
}

pub fn collection_result(reply: Result<Vec<u8>, String>) -> (out: Result<(), String>)
    ensures match reply {
        Err(e) => out == Err(e),
        Ok(bytes) => if bytes@.len() == 0 { out == Ok(()) } else {
            out matches Err(message) && message@ == "unexpected check-collection-v1 response"@
        },
    },
{
    let bytes = reply?;
    if collection_acknowledged(&bytes) { Ok(()) }
    else { Err("unexpected check-collection-v1 response".to_string()) }
}
}

#[cfg(not(verus_keep_ghost))]
use crate::query::invoke;
#[cfg(not(verus_keep_ghost))]
use crate::registration::Registry;
#[cfg(not(verus_keep_ghost))]
use crate::routes::Execution;
#[cfg(not(verus_keep_ghost))]
use crate::wire::Request;
#[cfg(not(verus_keep_ghost))]
use serde::Deserialize;
#[cfg(not(verus_keep_ghost))]
use serde_json::{Value, json};
#[cfg(not(verus_keep_ghost))]
use std::collections::BTreeMap;

// Projects returns a fully decoded original receipt. Retain its route-owned fields for replay.
#[cfg(not(verus_keep_ghost))]
#[derive(serde::Serialize, Deserialize)]
pub struct Receipt {
    pub process: crate::wire::Process,
    #[serde(flatten)]
    fields: BTreeMap<String, Value>,
}

#[cfg(not(verus_keep_ghost))]
#[derive(Deserialize)]
pub struct Operation {
    pub operation: String,
    pub status: String,
    pub error: Option<String>,
    pub receipt: Option<Receipt>,
}

#[cfg(not(verus_keep_ghost))]
#[derive(Deserialize)]
pub struct Collection {
    pub schema: String,
    pub status: String,
    pub reports: Vec<Value>,
    pub global_selected: Vec<String>,
    pub required_units: Vec<String>,
    pub tools: Value,
}

#[cfg(not(verus_keep_ghost))]
#[derive(Deserialize)]
pub struct Results {
    pub plan: String,
    pub scope: Option<String>,
    pub completion: Option<Collection>,
    pub selected: Vec<String>,
    pub tests: BTreeMap<String, String>,
    pub removed: BTreeMap<String, Option<String>>,
    pub executed: Vec<Operation>,
    pub blocked: Vec<Value>,
}

#[cfg(not(verus_keep_ghost))]
pub struct ProjectEvidence {
    pub wire: Value,
    pub results: Results,
    pub passed: bool,
}

#[cfg(not(verus_keep_ghost))]
#[derive(Deserialize)]
struct Reply {
    passed: bool,
    results: Value,
}

#[cfg(not(verus_keep_ghost))]
// verus-boundary 0fb89ea4f24a6454f2f877341849f02956a5aa26c86f8699b95fcc7d46502022 Invoke read-results-v1 and deserialize its original JSON receipt into ProjectEvidence.
pub fn read(req: &Request, registry: &Registry, raw: &Value) -> Result<ProjectEvidence, String> {
    let output = invoke(req, registry, "projects", "read-results-v1", raw)?;
    let reply: Reply = serde_json::from_slice(&output).map_err(|e| e.to_string())?;
    let results = Results::deserialize(&reply.results).map_err(|e| e.to_string())?;
    Ok(ProjectEvidence {
        wire: reply.results,
        results,
        passed: reply.passed,
    })
}

#[cfg(not(verus_keep_ghost))]
// verus-boundary 8f5d7d86370f59a94fe6243e6081f43019d9ae6737f2f2c2ee0ae994d8316944 Encode the collection request and pass the complete query result to collection_result.
pub fn check_collection(
    req: &Request,
    registry: &Registry,
    effective: &Value,
    plan: &Execution,
    results: &ProjectEvidence,
    retained: Option<Value>,
) -> Result<(), String> {
    let input = json!({"request":req,"effective_inputs":effective,"plan":plan,"results":results.wire,"retained":retained});
    collection_result(invoke(
        req,
        registry,
        "projects",
        "check-collection-v1",
        &input,
    ))
}
