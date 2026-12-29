//! Branch source-kind admission is a proved workflow policy.
#![allow(unexpected_cfgs)]
#[cfg(not(verus_keep_ghost))]
use vstd::prelude::verus;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
#[path = "branch.rs"]
pub mod branch;

verus! {

pub open spec fn same_field(actual: Option<&str>, expected: &str) -> bool {
    actual.is_some() && actual.unwrap()@ == expected@
}

pub fn context_field_matches(actual: Option<&str>, expected: &str) -> (matches: bool)
    ensures matches == same_field(actual, expected),
{
    match actual {
        Some(value) => value == expected,
        None => false,
    }
}

pub fn admit_context(
    digest: &str,
    expected_digest: &str,
    schema: Option<u64>,
    candidate: Option<&str>,
    expected_candidate: &str,
    base: Option<&str>,
    expected_base: &str,
) -> (admitted: bool)
    ensures admitted == (digest@ == expected_digest@ && schema == Some(2u64)
        && same_field(candidate, expected_candidate) && same_field(base, expected_base)),
{
    digest == expected_digest && schema == Some(2u64)
        && context_field_matches(candidate, expected_candidate)
        && context_field_matches(base, expected_base)
}

/// The original native admission must occur during the lifetime of its worktree.
pub fn ordered_admission(birth: i128, admission: i128, landing: i128) -> (valid: bool)
    ensures valid == (birth <= admission && admission <= landing),
{
    birth <= admission && admission <= landing
}

pub enum ObservationFailure { Stale, Invalid }

pub fn positive_id(id: Option<u64>) -> (ok: bool)
    ensures ok == (id.is_some() && id.unwrap() > 0),
{
    match id { Some(n) => n > 0, None => false }
}

pub fn required_field_matches(value: Option<&str>, other: Option<&str>) -> (same: bool)
    ensures same == (value.is_some() && value.unwrap()@.len() > 0
        && same_field(other, value.unwrap())),
{
    match value {
        Some(v) => !v.is_empty() && context_field_matches(other, v),
        None => false,
    }
}

pub fn detection_bound(schema: Option<&str>, detector: Option<&str>, initial: Option<bool>,
    detector_initial: Option<bool>, digest: bool, base: bool, candidate: bool) -> (ok: bool)
    ensures ok == (same_field(schema, "chrono-ci-inputs/v1")
        && same_field(detector, "chrono-ci-detection/v2")
        && initial == Some(false) && detector_initial == Some(false)
        && digest && base && candidate),
{
    context_field_matches(schema, "chrono-ci-inputs/v1")
        && context_field_matches(detector, "chrono-ci-detection/v2")
        && initial == Some(false) && detector_initial == Some(false)
        && digest && base && candidate
}

pub open spec fn paired_text(pair: (Option<&str>, Option<&str>)) -> bool {
    pair.0.is_some() && pair.0.unwrap()@.len() > 0 && same_field(pair.1, pair.0.unwrap())
}

/// The identity has to agree on every field, including the final one.
pub fn matching_fields(pairs: &[(Option<&str>, Option<&str>)]) -> (ok: bool)
    ensures ok == (forall|i: int| 0 <= i < pairs.len() ==> paired_text(#[trigger] pairs[i])),
{
    let mut i = 0;
    while i < pairs.len()
        invariant i <= pairs.len(),
            forall|k: int| 0 <= k < i ==> paired_text(#[trigger] pairs[k]),
        decreases pairs.len() - i,
    {
        let (first, second) = pairs[i];
        if !required_field_matches(first, second) { return false; }
        i += 1;
    }
    true
}

pub fn detection_identity(
    bound: bool, fields: &[(Option<&str>, Option<&str>); 7], same_run: bool,
) -> (ok: bool)
    ensures ok == (bound && same_run &&
        forall|i: int| 0 <= i < 7 ==> paired_text(#[trigger] fields[i])),
{
    bound && matching_fields(fields) && same_run
}

/// A mismatched original must be rejected before computing its digest.
pub fn publication_bound<E, F>(object: bool, same: bool, recorded: Option<&str>, digest: F)
    -> (out: Result<bool, E>)
    where F: FnOnce() -> Result<String, E>,
    requires object && same ==> digest.requires(()),
    ensures if !object || !same { out == Ok(false) } else {
        match out {
            Err(e) => digest.ensures((), Err(e)),
            Ok(valid) => exists|s: String| #[trigger] digest.ensures((), Ok(s))
                && valid == (recorded.is_some() && recorded.unwrap()@ == s@),
        }
    },
{
    if !object || !same { return Ok(false); }
    let value = digest()?;
    Ok(context_field_matches(recorded, value.as_str()))
}

pub struct PublicationIdentity<'a> {
    pub observed: bool,
    pub kind: Option<&'a str>,
    pub fields: [(Option<&'a str>, Option<&'a str>); 4],
    pub source_ref: bool,
    pub target_ref: bool,
    pub activity: bool,
    pub started: bool,
    pub source_head: bool,
    pub repository: Option<&'a str>,
    pub first: Option<&'a str>,
    pub target: Option<&'a str>,
}

pub fn publication_identity(p: PublicationIdentity) -> (ok: bool)
    ensures ok == (p.observed && same_field(p.kind, "integration") &&
        (forall|i: int| 0 <= i < 4 ==> paired_text(#[trigger] p.fields[i])) &&
        p.source_ref && p.target_ref && p.activity && p.started && p.source_head &&
        p.repository.is_some() && p.repository.unwrap()@.len() > 0 &&
        p.first.is_some() && p.first.unwrap()@.len() > 0 &&
        p.target.is_some() && p.target.unwrap()@.len() > 0),
{
    p.observed && context_field_matches(p.kind, "integration") && matching_fields(&p.fields)
        && p.source_ref && p.target_ref && p.activity && p.started && p.source_head
        && required_field_matches(p.repository, p.repository)
        && required_field_matches(p.first, p.first)
        && required_field_matches(p.target, p.target)
}

pub fn merge_parents(parents: &[String]) -> (out: Option<(&String, &String)>)
    ensures out == if parents.len() == 2 {
        Some((&parents[0], &parents[1]))
    } else { None },
{
    if parents.len() == 2 { Some((&parents[0], &parents[1])) } else { None }
}

pub fn publication_target(same_ref: bool, same_repo: bool, published: Option<u64>,
    target: Option<u64>) -> (ok: bool)
    ensures ok == (!(same_ref && same_repo) && published.is_some() && published.unwrap() > 0
        && target.is_some() && target.unwrap() > 0),
{
    (!same_ref || !same_repo) && positive_id(published) && positive_id(target)
}

pub struct PullFacts {
    pub event: bool, pub source: bool, pub number: Option<u64>,
    pub head_ref: bool, pub head_repo: bool, pub base_ref: bool, pub base_repo: bool,
    pub event_head: bool, pub report_head: bool, pub first_parent: bool,
    pub no_override: bool,
}

pub fn pull_matches(p: PullFacts) -> (ok: bool)
    ensures ok == (p.event && p.source && p.number.is_some() && p.number.unwrap() > 0
        && p.head_ref && p.head_repo && p.base_ref && p.base_repo
        && p.event_head && p.report_head && p.first_parent && p.no_override),
{
    p.event && p.source && positive_id(p.number) && p.head_ref && p.head_repo
        && p.base_ref && p.base_repo && p.event_head && p.report_head
        && p.first_parent && p.no_override
}

pub fn head_clock_allowed(same_repo: bool, target_is_base: bool, fork_is_base: bool,
    same_head: bool, first_head: bool, activity: Option<u64>,
    publication: Option<u64>, target: Option<u64>) -> (allowed: bool)
    ensures allowed == (same_repo && target_is_base && fork_is_base
        && same_head && !first_head && activity.is_some() && activity.unwrap() > 0
        && activity != publication && activity != target),
{
    same_repo && target_is_base && fork_is_base && same_head && !first_head
        && positive_id(activity) && activity != publication && activity != target
}

pub enum RoundSource { Local, Push, Pull, MissingCi }

/// A declared publication needs CI originals. Ordinary local rounds need none.
pub fn round_source(ci: bool, event: Option<&str>, source: Option<&str>, published: bool)
    -> (round: RoundSource)
    ensures round == if ci && same_field(event, "push") && same_field(source, "push-before-after") {
        RoundSource::Push
    } else if !published { RoundSource::Local }
    else if ci { RoundSource::Pull } else { RoundSource::MissingCi },
{
    if ci && context_field_matches(event, "push") && context_field_matches(source, "push-before-after") {
        RoundSource::Push
    } else if !published { RoundSource::Local }
    else if ci { RoundSource::Pull } else { RoundSource::MissingCi }
}

/// Local checks need no CI originals. Native checks must read the report
/// before the event and preserve the first error.
pub fn read_preparation<T,R,P>(source: RoundSource, report: R, payload: P)
    -> (out: Result<Option<(bool,T,T)>,String>)
    where R: FnOnce() -> Result<T,String>, P: FnOnce() -> Result<T,String>,
    requires report.requires(()), payload.requires(()),
    ensures match source {
        RoundSource::Local => out == Ok::<_,String>(None),
        RoundSource::MissingCi => out matches Err(e)
            && e@ == "E_BRANCH_CONTEXT: published branch requires native CI preparation"@,
        _ => match out {
            Ok(Some((push,r,p))) => push == (source is Push)
                && report.ensures((),Ok(r)) && payload.ensures((),Ok(p)),
            Err(e) => report.ensures((),Err(e)) ||
                (exists|r:T| #[trigger] report.ensures((),Ok(r)) && payload.ensures((),Err(e))),
            _ => false,
        },
    },
{
    let push = match source {
        RoundSource::Local => return Ok(None),
        RoundSource::MissingCi => return Err("E_BRANCH_CONTEXT: published branch requires native CI preparation".to_string()),
        RoundSource::Push => true,
        RoundSource::Pull => false,
    };
    let r = report()?;
    let p = payload()?;
    Ok(Some((push,r,p)))
}

/// Parent lookup belongs only to a pull request, after target admission.
pub fn finish_native<T,P,L,B>(push: bool, on_push: P, parents: L, bind: B)
    -> (out: Result<T,String>)
    where P: FnOnce() -> Result<T,String>, L: FnOnce() -> Result<Vec<String>,String>,
        B: FnOnce(Vec<String>) -> Result<T,String>,
    requires
        push ==> on_push.requires(()),
        !push ==> parents.requires(()),
        forall|v:Vec<String>| !push && parents.ensures((),Ok(v)) ==> #[trigger] bind.requires((v,)),
    ensures if push { on_push.ensures((),out) }
        else { (out matches Err(e) && parents.ensures((),Err(e))) ||
            exists|v:Vec<String>| #[trigger] parents.ensures((),Ok(v)) && bind.ensures((v,),out) },
{
    if push { on_push() } else { bind(parents()?) }
}

pub fn replay_matches(same_event: bool, same_source: bool) -> (ok: bool)
    ensures ok == (same_event && same_source),
{
    same_event && same_source
}

pub fn target_event<'a>(
    event: Option<&str>, pull: Option<&'a str>, push: Option<&str>, branch: Option<&'a str>,
) -> (out: Result<(&'a str, &'static str), &'static str>)
    ensures out == if same_field(event, "pull_request") {
        if pull.is_some() { Ok((pull.unwrap(), "pull_request_branches")) }
        else { Err("E_BRANCH_CONTEXT: missing ref") }
    } else if same_field(event, "push") && push.is_none() {
        Err("E_BRANCH_CONTEXT: missing ref")
    } else if same_field(event, "push") && branch.is_some() {
        Ok((branch.unwrap(), "push_branches"))
    } else { Err("E_BRANCH_CONTEXT: unregistered native integration target") },
{
    if context_field_matches(event, "pull_request") {
        return match pull {
            Some(target) => Ok((target, "pull_request_branches")),
            None => Err("E_BRANCH_CONTEXT: missing ref"),
        };
    }
    if context_field_matches(event, "push") {
        if push.is_none() { return Err("E_BRANCH_CONTEXT: missing ref"); }
        if let Some(name) = branch { return Ok((name, "push_branches")); }
    }
    Err("E_BRANCH_CONTEXT: unregistered native integration target")
}

pub fn select_target<'a, F>(primary: &'a str, target: &'a str, secondary: F)
    -> (out: Result<&'a str, String>)
    where F: FnOnce() -> Result<(), String>,
    requires target@ != primary@ ==> secondary.requires(()),
    ensures if target@ == primary@ { out == Ok(primary) } else {
        match out {
            Ok(t) => t == target && exists|v: ()| #[trigger] secondary.ensures((), Ok(v)),
            Err(e) => secondary.ensures((), Err(e)),
        }
    },
{
    if target == primary { return Ok(primary); }
    secondary()?;
    Ok(target)
}

pub fn provider_input<'a>(
    bound: bool, suffix: bool, operation: Option<&str>, tool: Option<&str>,
    command: Option<&str>, option: Option<&str>, path: Option<&'a str>, repeated: bool,
) -> (out: Option<&'a str>)
    ensures out == if bound && suffix && same_field(operation, "prepare.check.ci")
        && same_field(tool, "chrono-ci") && same_field(command, "check-inputs")
        && same_field(option, "--config") && !repeated { path } else { None },
{
    if bound && suffix && context_field_matches(operation, "prepare.check.ci")
        && context_field_matches(tool, "chrono-ci") && context_field_matches(command, "check-inputs")
        && context_field_matches(option, "--config") && !repeated { path } else { None }
}

/// GitHub event refs must describe concrete branches, never provider glob syntax.
pub fn concrete_branch(empty_component: bool, dot_component: bool,
    lock_component: bool, dot_end: bool, double_dot: bool, reflog: bool, forbidden: bool)
    -> (valid: bool)
    ensures valid == (!empty_component && !dot_component
        && !lock_component && !dot_end && !double_dot && !reflog && !forbidden),
{
    !empty_component && !dot_component
        && !lock_component && !dot_end && !double_dot && !reflog && !forbidden
}

pub fn provider_lists(schema: Option<&str>, collection: Option<&str>, member: bool,
    prefix: &str, concrete: bool, pushes: bool, pulls: bool)
    -> (listed: bool)
    ensures listed == (same_field(schema, "chrono-github-units/v2")
        && same_field(collection, "chrono-github-ci/v4")
        && concrete && (member || (prefix@ == "integration/"@ && pushes && pulls))),
{
    context_field_matches(schema, "chrono-github-units/v2")
        && context_field_matches(collection, "chrono-github-ci/v4")
        && concrete && (member || (prefix == "integration/" && pushes && pulls))
}

/// Secondary targets require both the candidate's fixed provider and its detector.
pub fn integration_target(bound: bool, suffix: bool, listed: bool, provider: &str,
    observed: Option<&str>, detected: Option<&str>) -> (ok: bool)
    ensures ok == (bound && suffix && listed && same_field(observed, provider)
        && same_field(detected, provider)),
{
    bound && suffix && listed && context_field_matches(observed, provider)
        && context_field_matches(detected, provider)
}

pub fn producer_consistent(published: bool, has_push: bool, same_push: bool) -> (ok: bool)
    ensures ok == (same_push && (has_push ==> published)),
{
    same_push && (!has_push || published)
}

/// A later attempt may reuse an earlier detection from the same run.
pub fn native_run_matches(same_repository: bool, same_run: bool, id: Option<u64>,
    detected: Option<u64>, job: Option<u64>) -> (ok: bool)
    ensures ok == (same_repository && same_run && id.is_some() && id.unwrap() > 0
        && detected.is_some() && job.is_some() && 0 < detected.unwrap() <= job.unwrap()),
{
    match (id, detected, job) {
        (Some(n), Some(d), Some(j)) => same_repository && same_run && n > 0 && d > 0 && d <= j,
        _ => false,
    }
}

pub struct PushRange<'a> {
    pub event: Option<&'a str>,
    pub source: Option<&'a str>,
    pub initial: Option<bool>,
    pub base: Option<&'a str>,
    pub candidate: Option<&'a str>,
    pub head: Option<&'a str>,
}

pub open spec fn fixed_push(r: PushRange, base: &str, candidate: &str) -> bool {
    same_field(r.event, "push") && same_field(r.source, "push-before-after")
        && r.initial == Some(false) && same_field(r.base, base)
        && same_field(r.candidate, candidate) && same_field(r.head, candidate)
}

pub fn matches_push(r: PushRange, base: &str, candidate: &str) -> (ok: bool)
    ensures ok == fixed_push(r, base, candidate),
{
    context_field_matches(r.event, "push") && context_field_matches(r.source, "push-before-after")
        && r.initial == Some(false) && context_field_matches(r.base, base)
        && context_field_matches(r.candidate, candidate) && context_field_matches(r.head, candidate)
}

pub struct PushInputs<'a> {
    pub operation: Option<&'a str>,
    pub kind: Option<&'a str>,
    pub dev_tip: Option<&'a str>,
    pub report_schema: Option<&'a str>,
    pub detector_schema: Option<&'a str>,
    pub digest: Option<&'a str>,
    pub report: PushRange<'a>,
    pub detection: PushRange<'a>,
}

pub struct PushEvent<'a> {
    pub branch: Option<&'a str>,
    pub repository: Option<&'a str>,
    pub before: Option<&'a str>,
    pub after: Option<&'a str>,
    pub created: Option<bool>,
    pub deleted: Option<bool>,
}

pub fn push_bound(i: PushInputs, e: PushEvent, digest: &str, branch: &str,
    repository: &str, base: &str, candidate: &str) -> (ok: bool)
    ensures ok == (same_field(i.operation, "validate.delta") && same_field(i.kind, "push")
        && same_field(i.dev_tip, base) && same_field(i.report_schema, "chrono-ci-inputs/v1")
        && same_field(i.detector_schema, "chrono-ci-detection/v2") && same_field(i.digest, digest)
        && fixed_push(i.report, base, candidate) && fixed_push(i.detection, base, candidate)
        && same_field(e.branch, branch) && same_field(e.repository, repository)
        && same_field(e.before, base) && same_field(e.after, candidate)
        && e.created == Some(false) && e.deleted == Some(false)),
{
    context_field_matches(i.operation, "validate.delta") && context_field_matches(i.kind, "push")
        && context_field_matches(i.dev_tip, base)
        && context_field_matches(i.report_schema, "chrono-ci-inputs/v1")
        && context_field_matches(i.detector_schema, "chrono-ci-detection/v2")
        && context_field_matches(i.digest, digest)
        && matches_push(i.report, base, candidate) && matches_push(i.detection, base, candidate)
        && context_field_matches(e.branch, branch) && context_field_matches(e.repository, repository)
        && context_field_matches(e.before, base) && context_field_matches(e.after, candidate)
        && e.created == Some(false) && e.deleted == Some(false)
}

pub fn observation_exit(failure: ObservationFailure) -> (code: u8)
    ensures code == if failure is Stale { 1u8 } else { 2u8 },
{
    match failure {
        ObservationFailure::Stale => 1,
        ObservationFailure::Invalid => 2,
    }
}

#[cfg_attr(not(verus_keep_ghost), derive(Clone, Copy, Debug, PartialEq, Eq))]
pub enum SourceKind {
    Feature,
    Integration,
}

/// A source branch is admissible only when exactly one registered prefix
/// matches and the source is not the target branch.
pub open spec fn source_kind(
    feature_prefix_matches: bool,
    integration_prefix_matches: bool,
    is_target_branch: bool,
) -> Option<SourceKind> {
    if is_target_branch || feature_prefix_matches == integration_prefix_matches {
        None
    } else if feature_prefix_matches {
        Some(SourceKind::Feature)
    } else {
        Some(SourceKind::Integration)
    }
}

pub fn select_source_kind(
    feature_prefix_matches: bool,
    integration_prefix_matches: bool,
    is_target_branch: bool,
) -> (kind: Option<SourceKind>)
    ensures kind == source_kind(
        feature_prefix_matches, integration_prefix_matches, is_target_branch,
    ),
{
    if is_target_branch || feature_prefix_matches == integration_prefix_matches {
        None
    } else if feature_prefix_matches {
        Some(SourceKind::Feature)
    } else {
        Some(SourceKind::Integration)
    }
}

/// A native merge round belongs to the target host even when a contributor's fork
/// has a source branch with the same name as the target. CI validates the repo pair.
pub fn integration_source(feature: bool, integration: bool, target: bool,
    publication_declared: bool, native_publication: bool) -> (kind: Option<SourceKind>)
    ensures kind == if publication_declared != native_publication { None }
        else if native_publication { Some(SourceKind::Integration) }
        else { source_kind(feature, integration, target) },
{
    if publication_declared != native_publication { None }
    else if native_publication { Some(SourceKind::Integration) }
    else { select_source_kind(feature, integration, target) }
}

/// PR round kind alone does not establish the source branch's lifetime.
#[cfg_attr(not(verus_keep_ghost), derive(Clone, Copy, Debug, PartialEq, Eq))]
pub enum Lifetime { Contribution, LongLived }

pub fn lifetime(kind: Option<&str>, feature: bool, namespace: bool, target: bool,
    declared: bool, published: bool, same_repo: bool, concrete: bool) -> (scope: Lifetime)
    ensures (scope is LongLived) == (same_field(kind, "integration")
        && source_kind(feature, namespace, target) == Some(SourceKind::Integration)
        && concrete && declared == published && (published ==> same_repo)),
{
    if context_field_matches(kind, "integration")
        && matches!(select_source_kind(feature, namespace, target), Some(SourceKind::Integration))
        && concrete && declared == published && (!published || same_repo) {
        Lifetime::LongLived
    } else {
        Lifetime::Contribution
    }
}

pub fn freshness_age(scope: Lifetime, branch_ns: u64, observation_ns: u64) -> (age: u64)
    ensures age == if scope is LongLived { observation_ns } else { branch_ns },
{
    match scope {
        Lifetime::Contribution => branch_ns,
        Lifetime::LongLived => observation_ns,
    }
}

pub fn distance_allowed(scope: Lifetime, behind: usize, max_behind: usize) -> (ok: bool)
    ensures ok == (scope is LongLived || behind <= max_behind),
{
    matches!(scope, Lifetime::LongLived) || commit_count_within_limit(behind, max_behind)
}

/// A branch is fresh with respect to the registered commit-count limit when
/// its measured distance does not exceed that limit.
pub open spec fn behind_within_limit(behind: usize, max_behind: usize) -> bool {
    behind <= max_behind
}

/// The production branch adapter supplies the measured commit count and the
/// normalized registered limit; the decision itself is proved here.
pub fn commit_count_within_limit(behind: usize, max_behind: usize) -> (allowed: bool)
    ensures allowed == behind_within_limit(behind, max_behind),
{
    behind <= max_behind
}

/// An observed non-negative age is admissible when it is at or below the
/// normalized nanosecond threshold supplied by the external-input adapter.
pub open spec fn age_limit(age_ns: u64, max_age_ns: u64) -> bool {
    age_ns <= max_age_ns
}

/// The production adapter owns time parsing and threshold normalization; the
/// freshness decision is owned by this proved predicate.
pub fn age_within_limit(age_ns: u64, max_age_ns: u64) -> (allowed: bool)
    ensures allowed == age_limit(age_ns, max_age_ns),
{
    age_ns <= max_age_ns
}

pub fn assess_age(age_ns: u64, max_age_ns: u64) -> (decision: Result<(), ObservationFailure>)
    ensures decision == if age_ns <= max_age_ns { Ok(()) } else { Err(ObservationFailure::Stale) },
{
    if age_within_limit(age_ns, max_age_ns) { Ok(()) } else { Err(ObservationFailure::Stale) }
}

/// RFC 3339 parsing supplies the offset in seconds and absolute timestamps.
pub fn is_utc_offset(seconds: i32) -> (valid: bool)
    ensures valid == (seconds == 0),
{
    seconds == 0
}

pub fn current_observation_allowed(current_ns: i128, original_ns: i128) -> (allowed: bool)
    ensures allowed == (current_ns >= original_ns),
{
    current_ns >= original_ns
}

#[cfg_attr(not(verus_keep_ghost), derive(Debug))]
pub enum AgeError {
    Negative,
    OutOfRange,
}

/// The time library supplies the signed duration. Keep the admitted value exact.
pub fn checked_age_ns(nanos: i128) -> (age: Result<u64, AgeError>)
    ensures
        match age {
            Ok(value) => value as int == nanos as int,
            Err(AgeError::Negative) => nanos < 0,
            Err(AgeError::OutOfRange) => nanos > u64::MAX as i128,
        },
{
    if nanos < 0 {
        Err(AgeError::Negative)
    } else if nanos > u64::MAX as i128 {
        Err(AgeError::OutOfRange)
    } else {
        Ok(nanos as u64)
    }
}

/// A shallow boundary is relevant when it truncates either endpoint after the fork.
pub fn truncates_branch_history(in_dev: bool, in_candidate: bool, in_fork: bool) -> (missing: bool)
    ensures missing == ((in_dev || in_candidate) && !in_fork),
{
    (in_dev || in_candidate) && !in_fork
}

pub fn fork_is_common(in_dev: bool, in_candidate: bool) -> (common: bool)
    ensures common == (in_dev && in_candidate),
{
    in_dev && in_candidate
}

#[cfg_attr(not(verus_keep_ghost), derive(Clone, Copy))]
pub enum BranchHistoryOrigin<'a> {
    Worktree(&'a str),
    GitHubPublication(&'a str),
}

/// Preserve the fork as the ancestry anchor for either source.
pub fn history_endpoints<'a>(origin: BranchHistoryOrigin<'a>, candidate: &'a str)
    -> (pair: (&'a str, &'a str))
    ensures match origin {
        BranchHistoryOrigin::Worktree(fork) => pair == (fork, fork),
        BranchHistoryOrigin::GitHubPublication(fork) => pair == (fork, candidate),
    },
{
    match origin {
        BranchHistoryOrigin::Worktree(fork) => (fork, fork),
        BranchHistoryOrigin::GitHubPublication(fork) => (fork, candidate),
    }
}

pub fn reachable_from_tip(difference: usize) -> (contains: bool)
    ensures contains == (difference == 0),
{
    difference == 0
}

#[verifier::prophetic]
pub open spec fn observed<Q>(q: &Q, commit: &str, tip: &str, found: bool) -> bool
    where Q: Fn(&str, &str) -> Result<usize, String>,
{
    exists|n: usize| #[trigger] q.ensures((commit, tip), Ok(n)) && found == (n == 0)
}

fn contains<Q>(q: &Q, tip: &str, commit: &str) -> (out: Result<bool, String>)
    where Q: Fn(&str, &str) -> Result<usize, String>,
    requires q.requires((commit, tip)),
    ensures match out {
        Ok(found) => observed(q, commit, tip, found),
        Err(e) => q.ensures((commit, tip), Err(e)),
    },
{
    match q(commit, tip) {
        Ok(n) => Ok(reachable_from_tip(n)),
        Err(e) => Err(e),
    }
}

#[verifier::prophetic]
pub open spec fn boundary_result<Q>(
    q: &Q, dev: &str, candidate: &str, fork: &str, b: &str, out: Result<(), String>,
) -> bool
    where Q: Fn(&str, &str) -> Result<usize, String>,
{
    (out.is_err() && q.ensures((b, dev), Err(out->Err_0))) ||
    exists|d: bool| #[trigger] observed(q, b, dev, d) && (
        (out.is_err() && q.ensures((b, candidate), Err(out->Err_0))) ||
        exists|c: bool| #[trigger] observed(q, b, candidate, c) && (
            (out.is_err() && q.ensures((b, fork), Err(out->Err_0))) ||
            exists|f: bool| #[trigger] observed(q, b, fork, f) &&
                if (d || c) && !f {
                    out.is_err() && out->Err_0@ == "E_HISTORY_MISSING: truncated ancestry beyond fork"@
                } else { out.is_ok() }
        )
    )
}

fn check_boundary<Q>(q: &Q, dev: &str, candidate: &str, fork: &str, b: &str)
    -> (out: Result<(), String>)
    where Q: Fn(&str, &str) -> Result<usize, String>,
    requires q.requires((b, dev)), q.requires((b, candidate)), q.requires((b, fork)),
    ensures boundary_result(q, dev, candidate, fork, b, out),
        out.is_ok() ==> out == Ok::<(), String>(()),
{
    let d = contains(q, dev, b)?;
    let c = contains(q, candidate, b)?;
    let f = contains(q, fork, b)?;
    if truncates_branch_history(d, c, f) {
        Err("E_HISTORY_MISSING: truncated ancestry beyond fork".to_string())
    } else {
        Ok(())
    }
}

#[verifier::prophetic]
pub open spec fn distance_result<Q>(
    q: &Q, dev: &str, candidate: &str, fork: &str, tip: &str, out: Result<usize, String>,
) -> bool
    where Q: Fn(&str, &str) -> Result<usize, String>,
{
    (out.is_err() && q.ensures((fork, dev), Err(out->Err_0))) ||
    exists|d: bool| #[trigger] observed(q, fork, dev, d) && (
        (out.is_err() && q.ensures((fork, candidate), Err(out->Err_0))) ||
        exists|c: bool| #[trigger] observed(q, fork, candidate, c) &&
            if d && c { q.ensures((dev, tip), out) } else {
                out.is_err() && out->Err_0@ == "E_BRANCH_CONTEXT: fork is not a common ancestor"@
            }
    )
}

fn count_from_common_fork<Q>(q: &Q, dev: &str, candidate: &str, fork: &str, tip: &str)
    -> (out: Result<usize, String>)
    where Q: Fn(&str, &str) -> Result<usize, String>,
    requires q.requires((fork, dev)), q.requires((fork, candidate)), q.requires((dev, tip)),
    ensures distance_result(q, dev, candidate, fork, tip, out),
{
    if !fork_is_common(contains(q, dev, fork)?, contains(q, candidate, fork)?) {
        return Err("E_BRANCH_CONTEXT: fork is not a common ancestor".to_string());
    }
    q(dev, tip)
}

#[verifier::prophetic]
pub open spec fn checked_text<Q>(
    q: &Q, dev: &str, candidate: &str, fork: &str, text: String, out: Result<(), String>,
) -> bool
    where Q: Fn(&str, &str) -> Result<usize, String>,
{
    exists|b: &str| b@ == text@ && #[trigger] boundary_result(q, dev, candidate, fork, b, out)
}

#[verifier::prophetic]
pub open spec fn cleared<Q>(
    q: &Q, dev: &str, candidate: &str, fork: &str, boundaries: &[String], end: int,
) -> bool
    where Q: Fn(&str, &str) -> Result<usize, String>,
{
    forall|i: int| 0 <= i < end ==>
        checked_text(q, dev, candidate, fork, #[trigger] boundaries[i], Ok(()))
}

#[verifier::prophetic]
pub open spec fn first_rejection<Q>(
    q: &Q, dev: &str, candidate: &str, fork: &str, boundaries: &[String], e: String,
) -> bool
    where Q: Fn(&str, &str) -> Result<usize, String>,
{
    exists|i: int| 0 <= i < boundaries.len() &&
        #[trigger] cleared(q, dev, candidate, fork, boundaries, i) &&
        checked_text(q, dev, candidate, fork, boundaries[i], Err(e))
}

/// A query supplies Git observations. Never count across an unresolved shallow boundary.
pub fn checked_distance<Q>(
    dev: &str, candidate: &str, origin: BranchHistoryOrigin, boundaries: &[String], q: &Q,
) -> (out: Result<usize, String>)
    where Q: Fn(&str, &str) -> Result<usize, String>,
    requires forall|a: &str, b: &str| #[trigger] q.requires((a, b)),
    ensures ({
        let (fork, tip) = match origin {
            BranchHistoryOrigin::Worktree(f) => (f, f),
            BranchHistoryOrigin::GitHubPublication(f) => (f, candidate),
        };
        (cleared(q, dev, candidate, fork, boundaries, boundaries.len() as int) &&
            distance_result(q, dev, candidate, fork, tip, out)) ||
        (out.is_err() && first_rejection(q, dev, candidate, fork, boundaries, out->Err_0))
    }),
{
    let (fork, tip) = history_endpoints(origin, candidate);
    walk_boundaries(q, dev, candidate, fork, boundaries)?;
    count_from_common_fork(q, dev, candidate, fork, tip)
}

fn walk_boundaries<Q>(
    q: &Q, dev: &str, candidate: &str, fork: &str, boundaries: &[String],
) -> (out: Result<(), String>)
    where Q: Fn(&str, &str) -> Result<usize, String>,
    requires forall|a: &str, b: &str| #[trigger] q.requires((a, b)),
    ensures match out {
        Ok(()) => cleared(q, dev, candidate, fork, boundaries, boundaries.len() as int),
        Err(e) => first_rejection(q, dev, candidate, fork, boundaries, e),
    },
{
    let mut pos = 0;
    while pos < boundaries.len()
        invariant
            pos <= boundaries.len(),
            cleared(q, dev, candidate, fork, boundaries, pos as int),
            forall|a: &str, b: &str| #[trigger] q.requires((a, b)),
        decreases boundaries.len() - pos,
    {
        let b = boundaries[pos].as_str();
        let result = check_boundary(q, dev, candidate, fork, b);
        assert(checked_text(q, dev, candidate, fork, boundaries[pos as int], result));
        result?;
        pos += 1;
    }
    Ok(())
}

}
