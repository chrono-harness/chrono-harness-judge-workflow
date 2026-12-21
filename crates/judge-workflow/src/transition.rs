#![allow(unexpected_cfgs)]
use vstd::prelude::*;

verus! {
pub fn matches_versions(old: Option<u64>, new: Option<u64>, from: u64, to: u64)
    -> (matched: bool)
    ensures matched == (old == Some(from) && new == Some(to)),
{
    old == Some(from) && new == Some(to)
}

pub fn retired_id(id: Option<&str>) -> (out: Result<&str, &'static str>)
    ensures out == match id {
        Some(value) => Ok(value),
        None => Err("invalid removed test identity"),
    },
{
    match id {
        Some(value) => Ok(value),
        None => Err("invalid removed test identity"),
    }
}

}

#[cfg(not(verus_keep_ghost))]
use crate::projects::Results;
#[cfg(not(verus_keep_ghost))]
use crate::registration::{Changes, Registry};
#[cfg(not(verus_keep_ghost))]
use crate::verified_transition::{self, RetirementError};
#[cfg(not(verus_keep_ghost))]
use crate::{facts, wire::Request};
#[cfg(not(verus_keep_ghost))]
use serde_json::{Value, json};
#[cfg(not(verus_keep_ghost))]
use std::collections::{BTreeMap, BTreeSet};
/// Adjudicate changed/removed identities; unchanged historical records are context.
#[cfg(not(verus_keep_ghost))]
// verus-boundary 76edd292c6f373b822d895729e6df839a4a23feb8bd369194966d118a0a34727 Supply Git snapshots and JSON versions to schema_changes, sort and deduplicate pairs in BTreeSet, filter via matches_versions and serialize the migration_row and admit_migration results.
pub fn evaluate(
    reader: &facts::Reader,
    req: &Request,
    b: &Registry,
    impact: &Value,
    results: &Results,
    costs: &Value,
) -> Result<Value, String> {
    let (decisions, ambiguities) = retirement_reports(
        b.changes.as_ref(),
        impact,
        &results.tests,
        &results.removed,
        &costs["declared_before"],
    )?;
    let base = reader.snapshot(facts::Endpoint::Base)?;
    let current = reader.snapshot(facts::Endpoint::Candidate)?;
    let (raw, raw_config) = (base.values, base.effective_path);
    let (now, now_config) = (current.values, current.effective_path);
    let changes = verified_transition::schema_changes(|key| {
        let op = if key == "config" {
            raw_config.as_str()
        } else {
            raw[&raw_config]["registries"][key].as_str().unwrap()
        };
        let np = if key == "config" {
            now_config.as_str()
        } else {
            now[&now_config]["registries"][key].as_str().unwrap()
        };
        let ov = raw[op]["schema_version"].as_u64().unwrap();
        let nv = now[np]["schema_version"].as_u64().unwrap();
        (ov, nv)
    });
    let changes: BTreeSet<_> = changes.into_iter().flatten().collect();
    let mut migrations = vec![];
    for (from, to) in changes {
        let rows: Vec<_> = b.workflow["migrations"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|m| {
                matches_versions(
                    m["from_version"].as_u64(),
                    m["to_version"].as_u64(),
                    from,
                    to,
                )
            })
            .collect();
        let m = verified_transition::migration_row(&rows)
            .map_err(super::verified_transition::MigrationError::message)?;
        let c = &b.conversion;
        let test = m
            .get("test")
            .and_then(Value::as_str)
            .map(|name| format!("test:{name}"));
        let replacement_test_passed = test
            .as_ref()
            .and_then(|test| results.tests.get(test))
            .map(String::as_str)
            == Some("passed");
        let conversion = serde_json::from_value::<crate::wire::Process>(c["process"].clone())
            .ok()
            .map(|p| super::verified_transition::ConversionFacts {
                process_succeeded: super::evidence::process(req, &p).is_ok(),
                declared_input_digest_matches: c["input_digest"] == p.stdin_sha256,
                actual_input_digest_matches: crate::wire::digest(&c["input"])
                    .map(|digest| digest == p.stdin_sha256)
                    .ok(),
                output_digest_matches: c["output_digest"] == p.stdout_sha256,
                decoded_output_matches: req
                    .decode::<Value>(&p.stdout_bytes)
                    .map(|output| c["output"] == output)
                    .ok(),
                mappings_match: c["output"]["mappings"] == m["mappings"],
            });
        super::verified_transition::admit_migration(super::verified_transition::MigrationFacts {
            declaration_count: rows.len(),
            has_script: m.get("script").is_some(),
            conversion_present: !c.is_null(),
            replacement_test_passed,
            script_matches: m["script"] == c["input"]["profile"]["script"],
            test_matches: m["test"] == c["input"]["profile"]["test"],
            conversion,
        })
        .map_err(super::verified_transition::MigrationError::message)?;
        migrations.push(m.clone());
    }
    Ok(
        json!({"retirements":decisions,"ambiguities":ambiguities,"migrations":migrations,"history_executed":false}),
    )
}

/// Resolve required repairs before reporting the declared test and owner retirements.
#[cfg(not(verus_keep_ghost))]
// verus-boundary 3ddbf03e0e5b8535bdb49d40d60182adab9612343aa0c9ae778492da7975f591 Supply native registration iterators and JSON reports to ordered_retirements after transition_inputs, repair_node, repair_target and repair_is_complete.
pub fn retirement_reports(
    changes: Option<&Changes>,
    impact: &Value,
    tests: &BTreeMap<String, String>,
    receipts: &BTreeMap<String, Option<String>>,
    old_costs: &Value,
) -> Result<(Vec<Value>, Vec<Value>), String> {
    let declarations = changes.map(|c| (c, c.requests.as_ref().map_err(String::as_str)));
    let (changes, requests, required_tests) =
        verified_transition::transition_inputs(declarations, impact["required_tests"].as_array())?;
    verified_transition::ordered_retirements(
        || {
            let mut ambiguities = vec![];
            for required in required_tests {
                let node = verified_transition::repair_node(required["node"].as_str())?;
                let Some(ambiguity) = changes.ambiguities.get(node) else {
                    continue;
                };
                let definitions = &ambiguity.definitions;
                let target = verified_transition::repair_target(
                    node,
                    requests.get(node).map(Option::as_deref),
                );
                if !verified_transition::repair_is_complete(
                    ambiguity.repaired,
                    tests.get(target).map(String::as_str),
                    old_costs.get(node).is_some(),
                ) {
                    return Err(format!(
                        "E_RETIREMENT: ambiguity needs explicit repair, old costs and executed replacement: {node}"
                    ));
                }
                ambiguities.push(json!({
                    "node": node, "definitions": definitions,
                    "replacement": target, "status": "repaired"
                }));
            }
            Ok(ambiguities)
        },
        || {
            changes
                .removed_tests
                .iter()
                .map(|(node, replacement)| {
                    retired_test_report(node, replacement, impact, tests, receipts, old_costs)
                })
                .collect()
        },
        || {
            changes
                .removed_owners
                .iter()
                .map(|owner| {
                    let replacement = owner.replacement.as_ref().map_err(Clone::clone)?;
                    Ok(json!({
                        "kind": owner.kind, "id": owner.id,
                        "replacement": replacement, "status": "declared-removal"
                    }))
                })
                .collect()
        },
    )
}

/// Assemble the workflow report for one removed test from the registered views.
#[cfg(not(verus_keep_ghost))]
// verus-boundary e4bfd3349cce31cb7649dfe1f5a03e33dde1576dbb565e21d7bb309493327552 Read the test key prefix and JSON retirement list and format the retired_id and retirement_status results.
pub fn retired_test_report(
    node: &str,
    replacement: &Result<Option<String>, String>,
    impact: &Value,
    tests: &BTreeMap<String, String>,
    receipts: &BTreeMap<String, Option<String>>,
    old_costs: &Value,
) -> Result<Value, String> {
    let id = retired_id(node.strip_prefix("test:"))?;
    let request = replacement.as_ref().map_err(Clone::clone)?.as_deref();
    let execution = request.and_then(|to| tests.get(to));
    let listed = impact["retired_tests"]
        .as_array()
        .ok_or("E_RETIREMENT: missing retired tests")?
        .contains(&json!(node));
    let status = verified_transition::retirement_status(
        request,
        execution.map(String::as_str),
        listed,
        receipts.get(node).map(Option::as_deref),
        old_costs.get(node).is_some(),
    )
    .map_err(|error| match error {
        RetirementError::ReplacementNotExecuted => {
            format!("E_REQUIRED_TEST_REMOVED: replacement not executed: {node}")
        }
        RetirementError::MissingObligation => {
            "E_RETIREMENT: execution did not preserve removed obligation".into()
        }
        RetirementError::MissingOldCost => format!("E_RETIREMENT: old cost missing: {node}"),
    })?;
    Ok(
        json!({"kind":"test","id":id,"replacement":request,"status":status,"executed_old_test":false}),
    )
}
