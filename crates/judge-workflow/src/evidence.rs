#![allow(unexpected_cfgs)]
use vstd::prelude::*;

verus! {
pub fn executable_matches(digest: bool, destination: bool) -> (ok: bool)
    ensures ok == (digest && destination),
{
    digest && destination
}

pub fn complete_predecessors(expected: usize, observed: usize, matched: usize) -> (ok: bool)
    ensures ok == (expected == matched && matched == observed),
{
    expected == observed && matched == expected
}

pub fn declaration<T>(definitions: Option<&[T]>) -> (item: Option<&T>)
    ensures item == match definitions {
        Some(d) if d.len() == 1 => Some(&d[0]), _ => None,
    },
{
    match definitions {
        Some(d) if d.len() == 1 => Some(&d[0]), _ => None,
    }
}

pub fn valid_inputs(schema: Option<&str>, identity: bool, base: bool, candidate: bool)
    -> (accepted: bool)
    ensures accepted == (schema.is_some()
        && (schema.unwrap()@ == "chrono-effective-inputs/v1"@
            || schema.unwrap()@ == "chrono-effective-inputs/v2"@)
        && identity && base && candidate),
{
    match schema {
        Some(s) => (s == "chrono-effective-inputs/v1" || s == "chrono-effective-inputs/v2")
            && identity && base && candidate,
        None => false,
    }
}

pub fn execution_scope(scoped: bool, contribution: bool) -> (ok: bool)
    ensures ok == (scoped ==> contribution),
{
    !scoped || contribution
}

pub fn execution_record(index: Option<usize>, unique: bool) -> (out: Option<usize>)
    ensures out == if unique { index } else { None },
{
    if unique { index } else { None }
}

pub fn location_kind(in_root: bool) -> (prefix: &'static str)
    ensures prefix@ == if in_root { "host"@ } else { "external"@ },
{
    if in_root { "host" } else { "external" }
}

#[derive(Copy, Clone)]
pub enum InputIdentity { Endpoints, SchemaAndEndpoints }

pub fn input_identity(present: bool, recognized: bool) -> (mode: Option<InputIdentity>)
    ensures match mode {
        Some(InputIdentity::Endpoints) => !present,
        Some(InputIdentity::SchemaAndEndpoints) => present && recognized,
        None => present && !recognized,
    },
{
    if !present { Some(InputIdentity::Endpoints) }
    else if recognized { Some(InputIdentity::SchemaAndEndpoints) }
    else { None }
}
}

#[cfg(not(verus_keep_ghost))]
use crate::projects::{self, ProjectEvidence};
#[cfg(not(verus_keep_ghost))]
use crate::registration::Registry;
#[cfg(not(verus_keep_ghost))]
use crate::routes::{self, Execution};
#[cfg(not(verus_keep_ghost))]
use crate::verified_execution;
#[cfg(not(verus_keep_ghost))]
use crate::wire::{self, Process as ProcessResult, Request, Response, Scope, Status};
#[cfg(not(verus_keep_ghost))]
use crate::{verified_certificate, verified_evidence};
#[cfg(not(verus_keep_ghost))]
use serde_json::{Value, json};
#[cfg(not(verus_keep_ghost))]
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

#[cfg(not(verus_keep_ghost))]
// verus-boundary 446c567ce6bf5360ea940c89d9e317cb59059958235fd13c8557030c943f7c1a Collect named JSON outputs for agreed_output with native null and equality observations.
pub fn output<'a>(req: &'a Request, key: &str) -> Result<&'a Value, String> {
    let values: Vec<_> = req
        .prior_results
        .iter()
        .filter_map(|r| r.outputs.get(key))
        .collect();
    crate::verified_certificate::agreed_output(
        &values,
        |i| !values[i].is_null(),
        |a, b| values[a] == values[b],
    )
    .ok_or_else(|| format!("E_WORKFLOW_INPUT: missing/conflicting {key}"))
}
#[cfg(not(verus_keep_ghost))]
// verus-boundary 8dd370318c9c2b368bec8b5e50b671bbc23821df433b156f4d5533f084ad9569 Forward the process receipt to the runner's check-process protocol.
pub fn process(req: &Request, p: &ProcessResult) -> Result<(), String> {
    req.evidence(json!({"operation":"check-process","process":p}))
}
#[cfg(not(verus_keep_ghost))]
// verus-boundary ee7b89910d155fe096352b9ff72c035e88ae0e230f0bdc99d869de0e904a97bd Decode observe-record, response and child process fields and pass their observed identity to admit_record.
pub fn record(req: &Request, v: &Value) -> Result<(Response, ProcessResult), String> {
    #[derive(serde::Deserialize)]
    struct Observed {
        record: Value,
        stdout_matches: bool,
    }
    let observed: Observed = req
        .evidence(json!({"operation":"observe-record","record":v}))
        .map_err(|error| match error.strip_prefix("E_RECORD_SHAPE: ") {
            Some(cause) => format!("E_WORKFLOW_EVIDENCE: {cause}"),
            None => error,
        })?;
    let v = &observed.record;
    let r: Response = serde_json::from_value(v["response"].clone())
        .map_err(|e| format!("E_WORKFLOW_EVIDENCE: {e}"))?;
    let p: ProcessResult = serde_json::from_value(v["process"].clone())
        .map_err(|e| format!("E_WORKFLOW_EVIDENCE: {e}"))?;
    let admitted = verified_evidence::admit_record(
        v["state"] == "executed",
        v["id"] == r.judge_id,
        v["request_id"] == r.request_id,
        v["request_digest"] == p.stdin_sha256,
        v["exit_code"] == 0,
        r.status < Status::Fail,
        observed.stdout_matches,
    );
    if !admitted {
        return Err("E_WORKFLOW_EVIDENCE: response/process identity".into());
    }
    Ok((r, p))
}
#[cfg(not(verus_keep_ghost))]
// verus-boundary cfab8d04f42638f7890410b046c2a75f8c7a77a627bbc1e024d8b1bb3362b677 Forward the complete execution evidence to execution_inner without unit contribution mode.
pub fn execution(
    req: &Request,
    registry: &Registry,
    plan: &Execution,
    evidence: &ProjectEvidence,
) -> Result<(), String> {
    execution_inner(req, registry, plan, evidence, false)
}
#[cfg(not(verus_keep_ghost))]
// verus-boundary 74de1f544b8068414ca1997cfddf59b991976cfd87e8d9dc10dded53b8b4721d Observe route replies, report sets and execution identities. Supply plan-indexed record lookup, native deduplication, route diagnostics and process checks to check_operations and check_receipt.
fn execution_inner(
    req: &Request,
    registry: &Registry,
    plan: &Execution,
    evidence: &ProjectEvidence,
    contribution: bool,
) -> Result<(), String> {
    let results = &evidence.results;
    let receipts: BTreeMap<_, _> = results
        .executed
        .iter()
        .filter_map(|row| {
            row.receipt
                .as_ref()
                .map(|receipt| (row.operation.as_str(), receipt))
        })
        .collect();
    let reply = crate::query::invoke(
        req,
        registry,
        "routes",
        "check-plan-receipts-v1",
        &json!({"plan":plan,"receipts":receipts}),
    )?;
    #[derive(serde::Deserialize)]
    struct ReceiptChecks {
        plan: String,
        operations: BTreeMap<String, Option<String>>,
    }
    let checks: ReceiptChecks = serde_json::from_slice(&reply).map_err(|e| e.to_string())?;
    if !verified_execution::admit_receipt_reply(
        checks.plan == plan.identity,
        checks.operations.len(),
        plan.operations.len(),
        plan.operations
            .iter()
            .all(|op| checks.operations.contains_key(&op.method.operation)),
    ) {
        return Err("E_WORKFLOW_EVIDENCE: route receipt query identity".into());
    }
    let selected: Vec<_> = plan.selected.keys().cloned().collect();
    if let Some(completion) = &results.completion {
        let admitted = verified_execution::admit_collected(
            completion.schema == "chrono-collected-completion/v1",
            completion.status == "passed",
            results.scope.as_deref() == Some("collect"),
            completion.global_selected == selected,
            results.executed.is_empty(),
            results.blocked.is_empty(),
            results.plan == plan.identity,
            results.selected == selected,
            results.tests.keys().cloned().collect::<Vec<_>>() == selected
                && results.tests.values().all(|status| status == "passed"),
        );
        if !admitted {
            return Err("E_WORKFLOW_EVIDENCE: invalid collected completion".into());
        }
        let required: BTreeSet<_> = completion.required_units.iter().cloned().collect();
        let mut report_units = BTreeSet::new();
        let unique_reports = completion.reports.iter().all(|report| {
            report["unit"]
                .as_str()
                .is_some_and(|unit| report_units.insert(unit.to_owned()))
        });
        let matched_required = report_units.intersection(&required).count();
        if !verified_execution::admit_unit_coverage(
            completion.required_units.len(),
            required.len(),
            completion.reports.len(),
            unique_reports,
            matched_required,
        ) {
            return Err("E_WORKFLOW_EVIDENCE: collected unit coverage is incomplete".into());
        }
        return Ok(());
    }
    let admitted = verified_execution::admit_execution(
        results.plan == plan.identity,
        execution_scope(results.scope.is_some(), contribution),
        results.selected == selected,
        results.tests.keys().cloned().collect::<Vec<_>>() == selected,
        evidence.passed,
        results.executed.len() == plan.operations.len(),
    );
    if !admitted {
        return Err("E_WORKFLOW_EVIDENCE: incomplete test execution".into());
    }
    let seen = std::cell::RefCell::new(BTreeSet::new());
    verified_execution::check_operations(plan.operations.len(), |i| {
        let op = &plan.operations[i];
        let index = verified_certificate::unique_record(results.executed.len(), |i| {
            results.executed[i].operation == op.method.operation
        });
        let index = execution_record(index, seen.borrow_mut().insert(&op.method.operation));
        let record = index.map(|index| {
            let result = &results.executed[index];
            (
                verified_execution::admit_operation(
                    result.error.is_some(),
                    result.status == "passed",
                ),
                result.receipt.as_ref(),
            )
        });
        verified_execution::check_receipt(
            record,
            || checks.operations[&op.method.operation].clone(),
            |receipt| process(req, &receipt.process),
        )
        .err()
    })
    .map_err(|(_, error)| error)
}
#[cfg(not(verus_keep_ghost))]
// verus-boundary 996eedd54d7e4a92b34f790d8c40d6332c0835483405c82e541e26d4301772fe Render the filesystem path with the prefix selected by location_kind.
pub fn relative(root: &Path, path: &Path) -> String {
    let local = path.strip_prefix(root);
    let prefix = location_kind(local.is_ok());
    format!("{prefix}:{}", local.unwrap_or(path).display())
}
#[cfg(not(verus_keep_ghost))]
// verus-boundary a712c3cfbff7648a9d2c2e2ab60157da4dfb9fe9efb811b784d235b5260a6ecc Read tool process observations and compare their rendered fields through first_mismatch.
fn tools(req: &Request, plan: &Execution) -> Result<Value, String> {
    let mut out = BTreeMap::new();
    for (id, t) in &plan.tools {
        process(req, &t.version)?;
        if verified_certificate::first_mismatch(5, |i| match i {
            0 => t.version.sha256 == t.sha256,
            1 => t.version.executable == t.path,
            2 => t.version.cwd == plan.root,
            3 => t.version.environment == plan.environment,
            _ => t.version.argv.first().map(String::as_str) == t.path.to_str(),
        })
        .is_some()
        {
            return Err("E_WORKFLOW_EVIDENCE: tool observation mismatch".into());
        }
        out.insert(id,json!({"program":t.program,"path":relative(&plan.root,&t.path),"sha256":t.sha256,"version_argv":&t.version.argv[1..],"version_stdout_sha256":t.version.stdout_sha256,"version_stderr_sha256":t.version.stderr_sha256}));
    }
    Ok(json!(out))
}
#[cfg(not(verus_keep_ghost))]
// verus-boundary a27b8bfcbad2a0eadc33d34997be19266464c2a13c33845325b1c1b53d42f832 Decode endpoint files and normalize native paths after input_identity and valid_inputs admit the bound commits and digest.
pub fn inputs(
    v: &Value,
    base: &str,
    candidate: &str,
    tree: &str,
    root: &Path,
) -> Result<Value, String> {
    const EXACT: &str = "chrono-effective-input-identity/v2";
    let marker = v.get("identity_schema");
    let digest = match input_identity(
        marker.is_some(),
        marker.and_then(Value::as_str) == Some(EXACT),
    ) {
        Some(InputIdentity::Endpoints) => wire::digest(&v["endpoints"])?,
        Some(InputIdentity::SchemaAndEndpoints) => {
            wire::digest(&(EXACT, &v["schema"], &v["endpoints"]))?
        }
        None => return Err("E_WORKFLOW_INPUT: unknown effective input identity schema".into()),
    };
    if !valid_inputs(
        v["schema"].as_str(),
        v["identity"] == digest,
        v["endpoints"]["base"]["commit"] == base,
        v["endpoints"]["candidate"]["commit"] == candidate,
    ) {
        return Err("E_WORKFLOW_INPUT: effective input identity".into());
    }
    let mut e = v["endpoints"].clone();
    e["candidate"]
        .as_object_mut()
        .ok_or("E_WORKFLOW_INPUT: endpoint")?
        .remove("commit");
    e["candidate"]["tree"] = tree.into();
    for name in ["base", "candidate"] {
        for f in e[name]["files"]
            .as_object_mut()
            .ok_or("E_WORKFLOW_INPUT: files")?
            .values_mut()
        {
            let p = f["location"].as_str().ok_or("E_WORKFLOW_INPUT: location")?;
            let p = Path::new(p);
            let normalized = if p.is_absolute() {
                relative(root, p)
            } else {
                format!("host:{}", p.display())
            };
            f["location"] = normalized.into();
        }
    }
    Ok(e)
}
#[cfg(not(verus_keep_ghost))]
// verus-boundary 9d68218903e22f60362f92304a433b97b4c5766a8501fddbbf514cf9fc421f74 Supply JSON identities, responses, routes and executable observations. Bind method_contracts to the plan, declaration lookup, expanded argv comparison and JSON serialization.
pub fn binding(
    req: &Request,
    r: &Registry,
    plan: &Execution,
    evidence: &ProjectEvidence,
    impact: &Value,
    effective: &Value,
) -> Result<Value, String> {
    let results = &evidence.results;
    if let Some(Scope::Unit { unit }) = &req.scope {
        if !verified_execution::admit_contribution(
            results.scope.as_deref() == Some(&format!("unit:{unit}")),
            results.completion.is_some(),
        ) {
            return Err("E_WORKFLOW_EVIDENCE: contribution identity".into());
        }
        execution_inner(req, r, plan, evidence, true)?;
    } else {
        execution(req, r, plan, evidence)?;
        if results.completion.is_some() {
            projects::check_collection(req, r, effective, plan, evidence, None)?;
        }
    }
    let methods = r.methods.as_ref().map_err(Clone::clone);
    let mut templates = BTreeMap::new();
    if let Ok(methods) = &methods {
        for op in &plan.operations {
            if let Some(definition) =
                declaration(methods.get(&op.method.operation).map(Vec::as_slice))
            {
                templates.insert(op.method.operation.as_str(), &definition.argv);
            }
        }
    }
    let context = routes::context(req, r, req, effective, &templates)?;
    if !verified_evidence::admit_plan_binding(
        plan.binding == context.binding,
        plan.root == req.candidate.root,
    ) {
        return Err("E_WORKFLOW_EVIDENCE: current plan binding".into());
    }
    let mut executables = BTreeMap::new();
    executables.insert("runner".to_string(),json!({"path":relative(&req.candidate.root,Path::new(&req.runner.path)),"sha256":req.runner.sha256}));
    let records = req.observations["judges"]
        .as_array()
        .ok_or("E_WORKFLOW_EVIDENCE: missing actual judge observations")?;
    let configured = r.judges["judges"].as_array().unwrap();
    let image_matches = |definition: &Value, actual: &str, digest: &str| {
        crate::installed_judge::judge_image(
            &r.config,
            &r.judges,
            definition,
            &req.observations["retained"]["candidate"]["files"],
            actual,
            digest,
        )
    };
    let mut seen = BTreeSet::new();
    for v in records {
        let (response, p) = record(req, v)?;
        let id = &response.judge_id;
        let index =
            verified_certificate::unique_record(configured.len(), |i| configured[i]["id"] == *id)
                .ok_or("E_WORKFLOW_EVIDENCE: executed judge binding")?;
        let definition = &configured[index];
        if !seen.insert(id.clone())
            || verified_certificate::first_mismatch(5, |i| match i {
                0 => v["binding"] == *definition,
                1 => crate::installed_judge::matches(
                    &req.candidate.root,
                    definition["executable"].as_str().unwrap(),
                    &p.executable,
                ),
                2 => crate::installed_judge::image_digest(&p.executable)
                    .is_ok_and(|actual| image_matches(definition, &actual, &p.sha256)),
                3 => p.cwd == req.candidate.root,
                _ => p.environment == plan.environment,
            })
            .is_some()
        {
            return Err("E_WORKFLOW_EVIDENCE: executed judge binding".into());
        }
        executables.insert(
            format!("judge:{id}"),
            json!({"path":relative(&req.candidate.root,&p.executable),"sha256":p.sha256}),
        );
    }
    let expected: BTreeSet<_> = configured
        .iter()
        .map(|j| j["id"].as_str().unwrap().to_string())
        .filter(|id| id != &req.judge_id)
        .collect();
    if !complete_predecessors(
        expected.len(),
        seen.len(),
        expected.intersection(&seen).count(),
    ) {
        return Err("E_WORKFLOW_EVIDENCE: workflow must follow all configured judges".into());
    }
    verified_certificate::check_predecessors(
        req.prior_results.len(),
        |i| {
            verified_certificate::unique_record(records.len(), |row| {
                records[row]["id"] == req.prior_results[i].judge_id
            })
        },
        |i, row| records[row]["response"] == serde_json::to_value(&req.prior_results[i]).unwrap(),
    )
    .map_err(|(_, message)| message)?;
    let myself = std::env::current_exe().map_err(|e| e.to_string())?;
    let index = verified_certificate::unique_record(configured.len(), |i| {
        configured[i]["id"] == req.judge_id
    })
    .ok_or("E_WORKFLOW_EVIDENCE: current workflow executable")?;
    let definition = &configured[index];
    let digest = crate::installed_judge::image_digest(&myself)?;
    let same_digest = image_matches(definition, &digest, &digest);
    let resolved = same_digest
        && crate::installed_judge::matches(
            &req.candidate.root,
            definition["executable"].as_str().unwrap(),
            &myself,
        );
    if !executable_matches(same_digest, resolved) {
        return Err("E_WORKFLOW_EVIDENCE: current workflow executable".into());
    }
    executables.insert(
        format!("judge:{}", req.judge_id),
        json!({"path":relative(&req.candidate.root,&myself),"sha256":digest}),
    );
    let methods = methods?;
    let contract = verified_evidence::method_contracts(
        plan.operations.len(),
        |i| declaration(methods.get(&plan.operations[i].method.operation).map(Vec::as_slice)),
        |i, definition| {
            let method = &plan.operations[i].method;
            verified_evidence::admit_method(
                &method.tool,
                &definition.tool,
                context.expanded.get(&method.operation) == Some(&method.argv),
            )
        },
        |i, definition| {
            let op = &plan.operations[i];
            json!({"method":definition,"predecessors":op.predecessors,"timeout_seconds":op.timeout_seconds,"output_limit_bytes":op.output_limit_bytes})
        },
    )
    .map_err(|(_, message)| message)?;
    Ok(
        json!({"base":req.base.commit,"candidate_tree":req.candidate.tree,"registry_digest":req.registries.digest,"executables":executables,"tools":if let Some(c)=&results.completion {c.tools.clone()} else {tools(req, plan)?},"environment":plan.environment,"effective_inputs":inputs(effective,&req.base.commit,&req.candidate.commit,&req.candidate.tree,&req.candidate.root)?,"required_tests":{"obligations":impact["required_tests"],"selected":plan.selected,"methods":contract}}),
    )
}
