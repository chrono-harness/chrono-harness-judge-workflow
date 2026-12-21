//! Workflow execution completion admission is a proved conjunction over facts
//! adapted from the concrete plan and results records.
#![allow(unexpected_cfgs)]

#[cfg(not(verus_keep_ghost))]
use vstd::prelude::verus;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[path = "verified_response.rs"]
pub mod response;

#[cfg(verus_keep_ghost)]
#[path = "main.rs"]
pub mod commands;
#[cfg(verus_keep_ghost)]
#[path = "lib.rs"]
pub mod workflow;

verus! {

pub enum VerdictMode<T> {
    Contribution(T),
    Global(GlobalMode),
}

pub enum GlobalMode {
    Push,
    Integration,
    Delivery,
    Ordinary,
}

/// A certificate is required only on the two explicit certificate paths.
/// Keep the payload and any failure of the selected operation intact.
pub fn global_verdict<T, E, P, C>(mode: GlobalMode, binding: T, produce: P, consume: C)
    -> (out: Result<(&'static str, Option<T>), E>)
    where P: FnOnce(T) -> Result<T, E>, C: FnOnce(T) -> Result<T, E>,
    requires
        mode is Integration ==> produce.requires((binding,)),
        mode is Delivery ==> consume.requires((binding,)),
    ensures match mode {
        GlobalMode::Integration => match out {
            Ok((name, Some(v))) => name@ == "integration_run"@ && produce.ensures((binding,),Ok(v)),
            Err(e) => produce.ensures((binding,),Err(e)),
            _ => false,
        },
        GlobalMode::Delivery => match out {
            Ok((name, Some(v))) => name@ == "delivery"@ && consume.ensures((binding,),Ok(v)),
            Err(e) => consume.ensures((binding,),Err(e)),
            _ => false,
        },
        GlobalMode::Push => out == Ok::<_,E>(("push_delta",None)),
        GlobalMode::Ordinary => out == Ok::<_,E>(("ordinary_delta",None)),
    },
{
    match mode {
        GlobalMode::Integration => Ok(("integration_run",Some(produce(binding)?))),
        GlobalMode::Delivery => Ok(("delivery",Some(consume(binding)?))),
        GlobalMode::Push => Ok(("push_delta",None)),
        GlobalMode::Ordinary => Ok(("ordinary_delta",None)),
    }
}

#[cfg(not(verus_keep_ghost))]
use crate::RunKind;
#[cfg(verus_keep_ghost)]
use self::workflow::RunKind;

/// A scoped unit contributes only. A native push is judged on its own execution.
/// The historical certificate requirement applies to explicit delivery runs.
pub fn verdict_mode<T>(
    unit: Option<T>,
    kind: RunKind,
    integration_required: bool,
) -> (mode: VerdictMode<T>)
    ensures mode == match unit {
        Some(unit) => VerdictMode::Contribution(unit),
        None => VerdictMode::Global(match kind {
            RunKind::Push => GlobalMode::Push,
            RunKind::Integration => GlobalMode::Integration,
            RunKind::Delivery if integration_required => GlobalMode::Delivery,
            RunKind::Delivery => GlobalMode::Ordinary,
        }),
    },
{
    match unit {
        Some(unit) => VerdictMode::Contribution(unit),
        None => VerdictMode::Global(match kind {
            RunKind::Push => GlobalMode::Push,
            RunKind::Integration => GlobalMode::Integration,
            RunKind::Delivery if integration_required => GlobalMode::Delivery,
            RunKind::Delivery => GlobalMode::Ordinary,
        }),
    }
}

/// Reject an invalid seal before evaluating any workflow evidence.
pub fn admitted_request<T, E>(request: T, admission: Result<(), E>) -> (result: Result<T, E>)
    ensures result == match admission {
        Ok(()) => Ok(request),
        Err(error) => Err(error),
    },
{
    match admission {
        Ok(()) => Ok(request),
        Err(error) => Err(error),
    }
}

pub fn admit_contribution(scope_matches: bool, has_completion: bool) -> (admitted: bool)
    ensures admitted == (scope_matches && !has_completion),
{
    scope_matches && !has_completion
}

/// The route query must name the plan and account for every operation.
pub fn admit_receipt_reply(
    plan_matches: bool, returned: usize, planned: usize, all_present: bool,
) -> (admitted: bool)
    ensures admitted == (plan_matches && returned == planned && all_present),
{
    plan_matches && returned == planned && all_present
}

pub fn admit_operation(has_error: bool, passed: bool) -> (admitted: bool)
    ensures admitted == (!has_error && passed),
{
    !has_error && passed
}

/// Preserve the route diagnostic before considering the process receipt.
pub fn check_receipt<T, R, P>(record: Option<(bool, Option<T>)>, route: R, process: P)
    -> (out: Result<(), String>)
    where R: FnOnce() -> Option<String>, P: FnOnce(T) -> Result<(), String>,
    requires
        route.requires(()),
        forall|t: T| record == Some((true, Some(t))) ==> #[trigger] process.requires((t,)),
    ensures match record {
        None => out is Err && out->Err_0@ == "E_WORKFLOW_EVIDENCE: duplicate/missing operation"@,
        Some((false, _)) => out is Err && out->Err_0@ == "E_WORKFLOW_EVIDENCE: failed operation"@,
        Some((true, receipt)) => (out is Err && route.ensures((), Some(out->Err_0))) ||
            (route.ensures((), None) && match receipt {
                None => out is Err && out->Err_0@ == "E_ROUTE_MISSING: missing execution receipt"@,
                Some(t) => process.ensures((t,), out),
            }),
    },
{
    let receipt = match record {
        None => return Err("E_WORKFLOW_EVIDENCE: duplicate/missing operation".to_string()),
        Some((false, _)) => return Err("E_WORKFLOW_EVIDENCE: failed operation".to_string()),
        Some((true, receipt)) => receipt,
    };
    if let Some(diagnostic) = route() {
        return Err(diagnostic);
    }
    match receipt {
        None => Err("E_ROUTE_MISSING: missing execution receipt".to_string()),
        Some(t) => process(t),
    }
}

/// Visit the plan in order. Preserve the first failing index and original diagnostic.
pub fn check_operations<F>(count: usize, check: F) -> (out: Result<(), (usize, String)>)
    where F: Fn(usize) -> Option<String>,
    requires forall|i: usize| i < count ==> check.requires((i,)),
    ensures match out {
        Ok(()) => forall|i: usize| i < count ==> check.ensures((i,), None),
        Err((i, error)) => i < count && check.ensures((i,), Some(error))
            && forall|j: usize| j < i ==> check.ensures((j,), None),
    },
{
    let mut i = 0usize;
    while i < count
        invariant
            i <= count,
            forall|j: usize| j < count ==> check.requires((j,)),
            forall|j: usize| j < i ==> check.ensures((j,), None),
        decreases count - i,
    {
        if let Some(error) = check(i) {
            return Err((i, error));
        }
        i += 1;
    }
    Ok(())
}

/// A collected execution is admissible only when every identity and shape
/// fact checked by the Rust adapter is present.
pub open spec fn collected_admissible(
    completion_schema: bool,
    completion_status: bool,
    collection_scope: bool,
    selected_identity: bool,
    no_executed_records: bool,
    no_blocked_records: bool,
    plan_identity: bool,
    result_selected_identity: bool,
    test_statuses: bool,
) -> bool {
    completion_schema
        && completion_status
        && collection_scope
        && selected_identity
        && no_executed_records
        && no_blocked_records
        && plan_identity
        && result_selected_identity
        && test_statuses
}

/// The adapter supplies the concrete comparisons; this function owns the
/// collected completion decision consumed by the workflow producer.
pub fn admit_collected(
    completion_schema: bool,
    completion_status: bool,
    collection_scope: bool,
    selected_identity: bool,
    no_executed_records: bool,
    no_blocked_records: bool,
    plan_identity: bool,
    result_selected_identity: bool,
    test_statuses: bool,
) -> (admitted: bool)
    ensures admitted == collected_admissible(
        completion_schema,
        completion_status,
        collection_scope,
        selected_identity,
        no_executed_records,
        no_blocked_records,
        plan_identity,
        result_selected_identity,
        test_statuses,
    ),
{
    completion_schema
        && completion_status
        && collection_scope
        && selected_identity
        && no_executed_records
        && no_blocked_records
        && plan_identity
        && result_selected_identity
        && test_statuses
}

pub fn admit_unit_coverage(
    required: usize,
    distinct_required: usize,
    reports: usize,
    unique_reports: bool,
    matched_required: usize,
) -> (admitted: bool)
    ensures admitted == (required == distinct_required && unique_reports
        && reports >= distinct_required && matched_required == distinct_required),
{
    required == distinct_required && unique_reports
        && reports >= distinct_required && matched_required == distinct_required
}

/// A non-collected execution is admissible only when its plan, scope,
/// selected tests, statuses and operation count agree with the plan.
pub open spec fn execution_admissible(
    plan_identity: bool,
    scope_allowed: bool,
    selected_identity: bool,
    test_identity: bool,
    all_passed: bool,
    operation_count: bool,
) -> bool {
    plan_identity
        && scope_allowed
        && selected_identity
        && test_identity
        && all_passed
        && operation_count
}

/// Consume adapted execution facts through the proved ordinary-execution
/// decision. Per-operation receipt and process checks remain in their owners.
pub fn admit_execution(
    plan_identity: bool,
    scope_allowed: bool,
    selected_identity: bool,
    test_identity: bool,
    all_passed: bool,
    operation_count: bool,
) -> (admitted: bool)
    ensures admitted == execution_admissible(
        plan_identity,
        scope_allowed,
        selected_identity,
        test_identity,
        all_passed,
        operation_count,
    ),
{
    plan_identity
        && scope_allowed
        && selected_identity
        && test_identity
        && all_passed
        && operation_count
}

}
