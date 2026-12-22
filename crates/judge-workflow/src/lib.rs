//! Workflow owns freshness, explicit evolution and integration evidence policy.
#![allow(unexpected_cfgs)]
use vstd::prelude::*;

verus! {
pub fn finish_result<T, E>(finish: Result<(), E>, verdict: Result<T, E>) -> (out: Result<T, E>)
    ensures out == match finish { Ok(()) => verdict, Err(e) => Err(e) },
{
    match finish { Ok(()) => verdict, Err(e) => Err(e) }
}

/// Keep the facts even when closing the reader overrides the verdict.
pub fn finish_reader<R, V, T, E, Read, Close>(
    reader: R, bound: bool, verdict: Result<V, E>, read: Read, close: Close,
) -> (out: (Option<T>, Result<V, E>))
    where Read: FnOnce(&R) -> Result<T, E>, Close: FnOnce(R) -> Result<(), E>,
    requires bound ==> read.requires((&reader,)), close.requires((reader,)),
    ensures
        (bound && out.0.is_none() && out.1.is_err() && read.ensures((&reader,), Err(out.1->Err_0))) ||
        ((if bound { out.0.is_some() && read.ensures((&reader,), Ok(out.0.unwrap())) }
            else { out.0.is_none() }) &&
            exists|status: Result<(), E>| #[trigger] close.ensures((reader,), status) &&
                out.1 == match status { Ok(()) => verdict, Err(e) => Err(e) }),
{
    let facts = if bound {
        match read(&reader) {
            Ok(value) => Some(value),
            Err(e) => return (None, Err(e)),
        }
    } else { None };
    (facts, finish_result(close(reader), verdict))
}

pub fn refresh_clock(push: bool, available: bool) -> (refresh: bool)
    ensures refresh == (!push && available),
{
    available && !push
}

pub fn global_selection<'a, T>(prior: Option<&'a T>, impact: &'a T) -> (selected: &'a T)
    ensures selected == match prior { Some(value) => value, None => impact },
{
    match prior { Some(value) => value, None => impact }
}

/// The first declaration is authoritative, including a malformed value.
/// Only complete absence allows the caller to use the impact selection.
pub fn first_selection<T, F>(count: usize, lookup: F) -> (out: Option<T>)
    where F: Fn(usize) -> Option<T>,
    requires forall|i: usize| i < count ==> lookup.requires((i,)),
    ensures match out {
        None => forall|i: usize| i < count ==> lookup.ensures((i,),None),
        Some(value) => exists|i: usize| i < count && #[trigger] lookup.ensures((i,),Some(value))
            && forall|j: usize| j < i ==> lookup.ensures((j,),None),
    },
{
    let mut i = 0;
    while i < count
        invariant i <= count,
            forall|j: usize| j < count ==> lookup.requires((j,)),
            forall|j: usize| j < i ==> lookup.ensures((j,),None),
        decreases count - i,
    {
        if let Some(value) = lookup(i) { return Some(value); }
        i += 1;
    }
    None
}

pub enum RunKind { Integration, Delivery, Push }

pub fn run_kind(kind: Option<&str>, integration_branch: bool, native_push: bool) -> (run: Option<RunKind>)
    ensures run == match kind {
        Some(s) if s@ == "push"@ && native_push => Some(RunKind::Push),
        Some(s) if s@ == "integration"@ && integration_branch => Some(RunKind::Integration),
        Some(s) if s@ == "delivery"@ => Some(RunKind::Delivery),
        _ => None,
    },
{
    match kind {
        Some(s) if s == "push" && native_push => Some(RunKind::Push),
        Some(s) if s == "integration" && integration_branch => Some(RunKind::Integration),
        Some(s) if s == "delivery" => Some(RunKind::Delivery),
        _ => None,
    }
}
}

#[cfg(not(verus_keep_ghost))]
mod branch;
#[cfg(not(verus_keep_ghost))]
mod certificate;
#[cfg(not(verus_keep_ghost))]
mod evidence;
#[cfg(not(verus_keep_ghost))]
mod installed_judge;
#[cfg(not(verus_keep_ghost))]
mod projects;
#[cfg(not(verus_keep_ghost))]
mod query;
#[cfg(not(verus_keep_ghost))]
pub use query::decode_query_result;
#[cfg(not(verus_keep_ghost))]
mod registration;
#[cfg(not(verus_keep_ghost))]
mod routes;
#[cfg(not(verus_keep_ghost))]
mod transition;
#[cfg(not(verus_keep_ghost))]
pub use transition::{retired_test_report, retirement_reports};
#[cfg(not(verus_keep_ghost))]
mod verified_branch;
#[cfg(not(verus_keep_ghost))]
mod verified_certificate;
#[cfg(not(verus_keep_ghost))]
mod verified_evidence;
#[cfg(not(verus_keep_ghost))]
mod verified_execution;
#[cfg(not(verus_keep_ghost))]
mod verified_transition;
#[cfg(not(verus_keep_ghost))]
use crate::routes::Execution;
#[cfg(not(verus_keep_ghost))]
use crate::verified_execution::VerdictMode;
#[cfg(not(verus_keep_ghost))]
pub use branch::{
    BranchHistoryOrigin, branch, check_observation_age, current_observation_age, history_distance,
    native_push_target, observation_age, published_round, registered_target,
};
#[cfg(not(verus_keep_ghost))]
mod facts;
#[cfg(not(verus_keep_ghost))]
mod session;
#[cfg(not(verus_keep_ghost))]
mod wire;
#[cfg(not(verus_keep_ghost))]
use crate::wire::{Request, Status};
#[cfg(not(verus_keep_ghost))]
use serde_json::{Value, json as value};

#[cfg(not(verus_keep_ghost))]
// verus-boundary 33e95aace6f087385c75a511a3c28706a8bd618edec0e55e671c9bd18d014748 Connect native streams and the reader to admitted_request, finish_reader, finish_result and classify_error.
pub fn evaluate_original(
    input: impl std::io::Read,
    mut output: impl std::io::Write,
) -> Result<(), String> {
    #[derive(serde::Deserialize)]
    struct Prepared {
        request: Request,
        admission: Result<(), String>,
    }
    let Prepared {
        mut request,
        admission,
    } = serde_json::from_reader(input).map_err(|e| e.to_string())?;
    let mut outputs = serde_json::Map::new();
    let run = || -> Result<Value, String> {
        let accepted = verified_execution::admitted_request(&request, admission)?;
        let reader = facts::Reader::for_request(accepted)?;
        let mut queries = registration::QueryFacts::default();
        let result = evaluate(accepted, &reader, &mut queries);
        let bound = reader.bound;
        let (facts, result) = finish_reader(
            reader,
            bound,
            result,
            |r| queries.finish(r),
            facts::Reader::finish,
        );
        if let Some(value) = facts {
            outputs.insert("git_facts".into(), value);
        }
        result
    };
    let result = run();
    let (status, findings) = match finish_result(request.finish(), result) {
        Ok(verdict) => {
            outputs.insert("workflow".into(), verdict);
            (Status::Pass, Vec::new())
        }
        Err(message) => {
            let (code, severity) =
                verified_execution::response::classify_error(&message, Status::Fail, Status::Error);
            (
                severity,
                vec![
                    value!({"code":code,"level":"error","message":message,"delta_refs":["/request/context"],"causes":[]}),
                ],
            )
        }
    };
    serde_json::to_writer(
        &mut output,
        &value!({"status":status,"findings":findings,"outputs":outputs}),
    )
    .map_err(|e| e.to_string())
}
#[cfg(not(verus_keep_ghost))]
// verus-boundary 687e0c3b24d455f94276916ffc2131c917f86082559e8881563757657a55ba47 Dispatch the registered judges and JSON outputs using admit_context, refresh_clock, run_kind, verdict_mode, first_selection, global_selection and global_verdict.
fn evaluate(
    req: &Request,
    reader: &facts::Reader,
    queries: &mut registration::QueryFacts,
) -> Result<Value, String> {
    let b: registration::Registry = serde_json::from_value(queries.read(req, reader, false)?)
        .map_err(|e| format!("invalid registration workflow view: {e}"))?;
    let ctx: Value = req.decode(&std::fs::read(&req.context.path).map_err(|e| e.to_string())?)?;
    if !verified_branch::admit_context(
        &wire::digest(&ctx)?,
        &req.context.sha256,
        ctx["schema_version"].as_u64(),
        ctx["candidate"].as_str(),
        &req.candidate.commit,
        ctx["base"].as_str(),
        &req.base.commit,
    ) {
        return Err("E_BRANCH_CONTEXT: workflow requires matching explicit v2 context".into());
    }
    let round = branch::native_round(req, reader, &ctx, &b.workflow, &b.config)?;
    let native_push = round.push_target.is_some();
    let mut state = match &round.push_target {
        Some(target) => value!({"kind":"push","source":"push-before-after","branch_ref":target}),
        None => branch::with_reader(reader, &req.candidate.commit, &ctx, &b.workflow, &round)?,
    };
    let observation = &req.observations["preparation"]["result"]["evidence"]["current_observation"];
    if refresh_clock(native_push, !observation.is_null()) {
        if !verified_branch::context_field_matches(
            observation["context_digest"].as_str(),
            &req.context.sha256,
        ) {
            return Err("E_BRANCH_CONTEXT: current observation context binding differs".into());
        }
        let age = round.current_age(&ctx, &b.workflow, observation)?;
        state["age_seconds"] = value!(age.as_seconds_f64());
        state["current_observation"] = observation.clone();
    }
    let kind = run_kind(
        ctx["run_kind"].as_str(),
        state["kind"] == "integration",
        native_push,
    )
    .ok_or("E_BRANCH_CONTEXT: invalid explicit run kind")?;
    let impact = evidence::output(req, "impact")?;
    if !verified_evidence::admit_impact(
        impact["schema"].as_str(),
        impact["delta"] == serde_json::to_value(&req.delta).unwrap(),
        impact["workflow"]["schema"].as_str(),
    ) {
        return Err("E_WORKFLOW_INPUT: impact identity".into());
    }
    let required = impact["workflow"]["integration_required"]
        .as_bool()
        .ok_or("E_WORKFLOW_INPUT: integration selection")?;
    let plan: Execution = serde_json::from_value(evidence::output(req, "execution_plan")?.clone())
        .map_err(|e| e.to_string())?;
    let results = projects::read(req, &b, evidence::output(req, "tests")?)?;
    let effective = b.effective_inputs.as_ref().map_err(Clone::clone)?;
    let binding = evidence::binding(req, &b, &plan, &results, impact, effective)?;
    let unit = match &req.scope {
        Some(wire::Scope::Unit { unit }) => Some(unit),
        _ => None,
    };
    let mode = match verified_execution::verdict_mode(unit, kind, required) {
        VerdictMode::Global(mode) => mode,
        VerdictMode::Contribution(unit) => {
            let prior = first_selection(req.prior_results.len(), |i| {
                req.prior_results[i].outputs.get("global_selected")
            });
            let global_selected = global_selection(prior, &impact["tests"]);
            let selected: std::collections::BTreeSet<String> =
                serde_json::from_value((*global_selected).clone())
                    .map_err(|e| format!("E_WORKFLOW_INPUT: global selection: {e}"))?;
            let required_units:Vec<String>=req.evidence(value!({"operation":"required-units","units":req.observations["execution_units"]["units"],"selected":selected})).map_err(|e|format!("E_WORKFLOW_INPUT: execution units: {e}"))?;
            return Ok(value!({
                "schema":"chrono-workflow-verdict/v1",
                "mode":"contribution",
                "acceptance":"unit-only; global completion requires collection",
                "unit":unit,
                "global_selected":global_selected,
                "selected":plan.selected,
                "required_units":required_units,
                "integration_required":impact["workflow"]["integration_required"],
                "integration":Value::Null,
                "completion":"pending collection",
                "binding":binding
            }));
        }
    };
    let transitions = transition::evaluate(
        reader,
        req,
        &b,
        impact,
        &results.results,
        evidence::output(req, "costs")?,
    )?;
    certificate::validate_bind(&b)?;
    let (mode, integration) = verified_execution::global_verdict(
        mode,
        binding,
        |binding| certificate::produce(req, &b, &ctx, binding, &plan, &results, effective),
        |binding| {
            certificate::consume(
                queries,
                reader,
                req,
                &b,
                &ctx,
                &binding,
                (!observation.is_null()).then_some(observation),
            )
        },
    )?;
    Ok(
        value!({"schema":"chrono-workflow-verdict/v1","mode":mode,"branch":state,"integration_required":required,"integration":integration,"transitions":transitions,"input_completeness_proven":false}),
    )
}
