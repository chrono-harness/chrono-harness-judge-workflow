#![allow(unexpected_cfgs)]
use vstd::prelude::*;

verus! {
/// Empty strings do not supply branch names, Git identities or timestamps.
pub fn required_text(value: Option<&str>) -> (field: Option<&str>)
    ensures match value {
        Some(v) => field == if v@.len() > 0 { Some(v) } else { None },
        None => field.is_none(),
    },
{
    match value { Some(v) if !v.is_empty() => Some(v), _ => None }
}
}

#[cfg(not(verus_keep_ghost))]
use crate::facts;
#[cfg(not(verus_keep_ghost))]
use crate::verified_branch::{self, ObservationFailure, SourceKind};
#[cfg(not(verus_keep_ghost))]
use serde_json::{Value, json};
#[cfg(not(verus_keep_ghost))]
use std::path::Path;
#[cfg(not(verus_keep_ghost))]
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
#[cfg(not(verus_keep_ghost))]
// verus-boundary 6097811aecd56ecaf581a54bf0e752a0b7c68a8827e1fe0f20a610e7e14812d0 Read a JSON string and report the missing key when required_text rejects it.
fn text<'a>(v: &'a Value, k: &str) -> Result<&'a str, String> {
    required_text(v[k].as_str()).ok_or_else(|| format!("E_BRANCH_CONTEXT: missing {k}"))
}
#[cfg(not(verus_keep_ghost))]
// verus-boundary b038cebfe7c75803a1f3af346eebec37e8044b5845fa05268f86f7567750c6e7 Parse RFC3339 via time and report any offset rejected by is_utc_offset.
fn moment(v: &Value, k: &str) -> Result<OffsetDateTime, String> {
    let d = OffsetDateTime::parse(text(v, k)?, &Rfc3339)
        .map_err(|e| format!("E_BRANCH_CONTEXT: {k}: {e}"))?;
    if !verified_branch::is_utc_offset(d.offset().whole_seconds()) {
        return Err("E_BRANCH_CONTEXT: time must be UTC".into());
    }
    Ok(d)
}
/// Registered observation freshness, shared with the local round producer.
/// The caller supplies the observation; this predicate never reads a clock.
#[cfg(not(verus_keep_ghost))]
// verus-boundary 8e066bf3d6a21e5b54696041e85a454ca4d0655e67007280bb0f3549a0c0b17f Expose the native Duration or its diagnostic string.
pub fn observation_age(ctx: &Value, w: &Value) -> Result<time::Duration, String> {
    observed_age(ctx, w).map_err(|failure| failure.message)
}
#[cfg(not(verus_keep_ghost))]
struct AgeFailure {
    reason: ObservationFailure,
    message: String,
}
#[cfg(not(verus_keep_ghost))]
impl From<String> for AgeFailure {
    // verus-boundary a09c3b1ff21fae0f3e819680593e2188a4c878f60ab505b9251d81e107204d43 Wrap time and JSON adapter errors as invalid-input diagnostics.
    fn from(message: String) -> Self {
        Self {
            reason: ObservationFailure::Invalid,
            message,
        }
    }
}
#[cfg(not(verus_keep_ghost))]
// verus-boundary 2ecaaa872844247337fd3a5835331411c8c3738aa92fa0bfb2f27431bc32d808 Parse the original observation timestamp and pass it to the native duration adapter.
fn observed_age(ctx: &Value, w: &Value) -> Result<time::Duration, AgeFailure> {
    age_at(ctx, w, moment(ctx, "observed_at")?, None)
}
/// Check the local context producer's original timestamps with the same policy as the judge.
#[cfg(not(verus_keep_ghost))]
// verus-boundary 525c2f1bdcd6bf353168dc2eb1708068733653167965e1672813c04797bc50b9 Decode the observation stream and serialize the proved observation_exit with its diagnostic.
pub fn check_observation_age(input: impl std::io::Read) -> Result<(), (u8, String)> {
    let request: Value = serde_json::from_reader(input).map_err(|error| {
        (
            verified_branch::observation_exit(ObservationFailure::Invalid),
            format!("E_BRANCH_CONTEXT: invalid observation request: {error}"),
        )
    })?;
    observed_age(&request["context"], &request["workflow"])
        .map(|_| ())
        .map_err(|failure| {
            (
                verified_branch::observation_exit(failure.reason),
                failure.message,
            )
        })
}
/// Admission can observe now without changing the original common context.
#[cfg(not(verus_keep_ghost))]
// verus-boundary a386ea47415be258144874402f7ca15470f9cbf195e31959d9a995488a4dec0c Forward JSON observations without a published head timestamp to current_age.
pub fn current_observation_age(
    ctx: &Value,
    w: &Value,
    observation: &Value,
) -> Result<time::Duration, String> {
    NativeRound::default().current_age(ctx, w, observation)
}
#[cfg(not(verus_keep_ghost))]
impl NativeRound {
    // verus-boundary a7ca29e250b40079c494e47137b5f3aa964c6259caf73a592c06e70f897c0718 Convert the JSON observation to time::OffsetDateTime and pass the retained head clock.
    pub fn age(&self, ctx: &Value, w: &Value) -> Result<time::Duration, String> {
        age_at(ctx, w, moment(ctx, "observed_at")?, self.head_time)
            .map_err(|failure| failure.message)
    }

    // verus-boundary 4e6fd806aea04876b49dc91414b112a0c66a4c86e700721870814fe485ff81a5 Compare the original JSON publications and parse the timestamp after producer_consistent.
    pub(crate) fn from_producer(branch: &Value, ctx: &Value) -> Result<Self, String> {
        let published = branch["source"] == "github-branch-publication";
        let push = branch.get("head_publication");
        if !verified_branch::producer_consistent(
            published,
            push.is_some(),
            push == ctx["github_branch_publication"].get("head_publication"),
        ) {
            return Err("producer head publication differs".into());
        }
        Ok(Self {
            published,
            push_target: None,
            head_time: push.map(|v| moment(v, "published_at")).transpose()?,
        })
    }

    // verus-boundary 1440b39df17a424cc3f9b1fce8c9c515c9e989a581315f51d7ebdd741d9a82d9 Convert decimal nanoseconds through time and query current_observation_allowed before duration conversion.
    pub(crate) fn current_age(
        &self,
        ctx: &Value,
        w: &Value,
        observation: &Value,
    ) -> Result<time::Duration, String> {
        let nanos = observation["unix_timestamp_nanos"]
            .as_str()
            .ok_or("E_BRANCH_CONTEXT: current observation missing")?
            .parse()
            .map_err(|_| "E_BRANCH_CONTEXT: invalid current observation")?;
        let current =
            OffsetDateTime::from_unix_timestamp_nanos(nanos).map_err(|e| e.to_string())?;
        let original = moment(ctx, "observed_at")?;
        if !verified_branch::current_observation_allowed(nanos, original.unix_timestamp_nanos()) {
            return Err(
                "E_BRANCH_CONTEXT: current observation precedes original production".into(),
            );
        }
        age_at(ctx, w, current, self.head_time).map_err(|failure| failure.message)
    }
}
#[cfg(not(verus_keep_ghost))]
// verus-boundary 557f3d70333d809e089e007644890ae5e76dca6441d41acdf7c301a4f2828728 Normalize the time duration and JSON hour threshold into nanoseconds for checked_age_ns and assess_age.
fn age_at(
    ctx: &Value,
    w: &Value,
    observed: OffsetDateTime,
    head_time: Option<OffsetDateTime>,
) -> Result<time::Duration, AgeFailure> {
    let age = observed
        - match head_time {
            Some(time) => time,
            None => moment(ctx, "branch_started_at")?,
        };
    let age_ns = verified_branch::checked_age_ns(age.whole_nanoseconds()).map_err(|reason| {
        match reason {
            verified_branch::AgeError::Negative => "E_BRANCH_CONTEXT: negative age",
            verified_branch::AgeError::OutOfRange => {
                "E_BRANCH_CONTEXT: age exceeds supported range"
            }
        }
        .to_string()
    })?;
    let hours = w["staleness"]["max_age_hours"]
        .as_f64()
        .filter(|v| v.is_finite() && *v >= 0.0)
        .ok_or_else(|| "E_BRANCH_CONTEXT: invalid age threshold".to_string())?;
    let threshold_ns = hours * 3_600_000_000_000.0;
    // The JSON number is an external input. Normalize it once at the adapter
    // boundary; the admission decision itself is the proved Verus predicate.
    let max_age_ns = if threshold_ns >= u64::MAX as f64 {
        u64::MAX
    } else {
        threshold_ns as u64
    };
    verified_branch::assess_age(age_ns, max_age_ns).map_err(|reason| AgeFailure {
        reason,
        message: format!("E_BRANCH_STALE: age_ns={}", age_ns),
    })?;
    Ok(age)
}
/// Bind a target push to the current check's retained GitHub event and CI report.
#[cfg(not(verus_keep_ghost))]
// verus-boundary e85b54be4c1a11ccd69332b82e0f5df7c7659a2e8c5474ee7beeeaa2d96ade7e Adapt JSON fields to push_bound and format the registered target ref.
pub fn native_push_target<'a>(
    ctx: &Value,
    digest: &str,
    target: &'a str,
    report: &Value,
    payload: &Value,
) -> Result<&'a str, String> {
    let detection = &report["detection"];
    let base = text(ctx, "base")?;
    let candidate = text(ctx, "candidate")?;
    let repository = text(detection, "repository")?;
    let range: fn(&Value) -> verified_branch::PushRange<'_> = |value| verified_branch::PushRange {
        event: value["event"].as_str(),
        source: value["source"].as_str(),
        initial: value["initial"].as_bool(),
        base: value["base"].as_str(),
        candidate: value["candidate"].as_str(),
        head: value["event_head"].as_str(),
    };
    let inputs = verified_branch::PushInputs {
        operation: ctx["operation"].as_str(),
        kind: ctx["run_kind"].as_str(),
        dev_tip: ctx["dev_tip"].as_str(),
        report_schema: report["schema"].as_str(),
        detector_schema: detection["schema"].as_str(),
        digest: report["full_context"]["semantic_digest"].as_str(),
        report: range(report),
        detection: range(detection),
    };
    let event = verified_branch::PushEvent {
        branch: payload["ref"].as_str(),
        repository: payload["repository"]["full_name"].as_str(),
        before: payload["before"].as_str(),
        after: payload["after"].as_str(),
        created: payload["created"].as_bool(),
        deleted: payload["deleted"].as_bool(),
    };
    if !verified_branch::push_bound(
        inputs,
        event,
        digest,
        &format!("refs/heads/{target}"),
        repository,
        base,
        candidate,
    ) {
        return Err("E_BRANCH_CONTEXT: native push differs from its fixed range or context".into());
    }
    Ok(target)
}

/// Evidence selected by the detector and replayed from the actual native run.
#[cfg(not(verus_keep_ghost))]
#[derive(Default, Debug)]
pub struct NativeRound {
    pub(crate) push_target: Option<String>,
    published: bool,
    head_time: Option<OffsetDateTime>,
}

#[cfg(not(verus_keep_ghost))]
// verus-boundary 13a02a1d9b4c11ee67e8938e24918ed8aec51796937073d1b1dd1e7284502d1c Extract bound GitHub report, origin, and parent fields for detection_bound, required_field_matches, publication_target, pull_matches, head_clock_allowed and ordered_admission.
pub fn published_round(
    ctx: &Value,
    digest: &str,
    target: &str,
    report: &Value,
    payload: &Value,
    parents: &[String],
) -> Result<NativeRound, String> {
    let publication = &ctx["github_branch_publication"];
    let detection = &report["detection"];
    let run = &report["native_run"];
    let observation = &detection["worktree_observation"];
    let origin = &observation["origin"];
    let invalid = "E_BRANCH_CONTEXT: published branch differs from the bound native run";
    if !verified_branch::detection_bound(
        report["schema"].as_str(),
        detection["schema"].as_str(),
        report["initial"].as_bool(),
        detection["initial"].as_bool(),
        report["full_context"]["semantic_digest"] == digest,
        report["base"] == ctx["base"],
        report["candidate"] == ctx["candidate"],
    ) || ["event", "source", "base", "candidate", "event_head"]
        .iter()
        .any(|k| {
            !verified_branch::required_field_matches(report[k].as_str(), detection[k].as_str())
        })
        || !verified_branch::required_field_matches(
            detection["repository"].as_str(),
            publication["target_repository"].as_str(),
        )
        || !verified_branch::required_field_matches(
            detection["repository"].as_str(),
            payload["repository"]["full_name"].as_str(),
        )
        || !same_native_run(run, detection)
    {
        return Err(
            "E_BRANCH_CONTEXT: native detection differs from the checked range, repository or run"
                .into(),
        );
    }
    if !publication.is_object()
        || origin["publication"] != *publication
        || origin["source_context_sha256"] != crate::wire::digest(publication)?
        || observation["observed_at"] != ctx["observed_at"]
        || ctx["run_kind"] != "integration"
        || ["branch_ref", "fork_point", "branch_started_at", "run_kind"]
            .iter()
            .any(|k| !verified_branch::required_field_matches(origin[k].as_str(), ctx[k].as_str()))
        || publication["source_ref"] != ctx["branch_ref"]
        || publication["target_ref"] != target
        || !verified_branch::publication_target(
            publication["source_ref"] == target,
            publication["repository"] == publication["target_repository"],
            publication["publication_activity"].as_u64(),
            publication["target_activity"].as_u64(),
        )
        || publication["published_at"] != ctx["branch_started_at"]
        || publication["first_remote_commit"] != origin["source_head"]
        || ["repository", "first_remote_commit", "target_commit"]
            .iter()
            .any(|k| publication[k].as_str().is_none_or(str::is_empty))
    {
        return Err(
            "E_BRANCH_CONTEXT: detector's publication differs from its original branch and target"
                .into(),
        );
    }
    let mut round = NativeRound {
        published: true,
        ..Default::default()
    };
    let pr = &payload["pull_request"];
    let [base, head] = parents else {
        return Err(invalid.into());
    };
    if !verified_branch::pull_matches(verified_branch::PullFacts {
        event: report["event"] == "pull_request",
        source: report["source"] == "pr-workflow-merge-tree",
        number: pr["number"].as_u64(),
        head_ref: pr["head"]["ref"] == ctx["branch_ref"],
        head_repo: pr["head"]["repo"]["full_name"] == publication["repository"],
        base_ref: pr["base"]["ref"] == target,
        base_repo: pr["base"]["repo"]["full_name"] == publication["target_repository"],
        event_head: pr["head"]["sha"] == *head,
        report_head: report["event_head"] == *head,
        first_parent: report["base"] == *base,
        no_override: observation["pull_admission"].is_null(),
    }) {
        return Err(invalid.into());
    }
    // The original branch remains the ancestry anchor. Only the detector's
    // digest-bound push for this exact PR range can supply a later clock.
    let Some(push) = publication.get("head_publication") else {
        return Ok(round);
    };
    let time = moment(push, "published_at")?;
    if !verified_branch::head_clock_allowed(
        publication["repository"] == publication["target_repository"],
        publication["target_commit"] == ctx["base"],
        ctx["fork_point"] == ctx["base"],
        push["head"] == *head,
        push["head"] == publication["first_remote_commit"],
        push["activity"].as_u64(),
        publication["publication_activity"].as_u64(),
        publication["target_activity"].as_u64(),
    ) || !verified_branch::ordered_admission(
        moment(ctx, "branch_started_at")?.unix_timestamp_nanos(),
        time.unix_timestamp_nanos(),
        moment(ctx, "observed_at")?.unix_timestamp_nanos(),
    ) {
        return Err("E_BRANCH_CONTEXT: head publication differs from the fixed PR range".into());
    }
    round.head_time = Some(time);
    Ok(round)
}

#[cfg(not(verus_keep_ghost))]
// verus-boundary 386889c2b8a784b4d2d0906ac06df3a9ec0cbb6d2f715c224159f672587d3571 Read raw repository and run identity equality and numeric attempts for native_run_matches.
fn same_native_run(run: &Value, detection: &Value) -> bool {
    verified_branch::native_run_matches(
        run["repository"] == detection["repository"],
        run["run_id"] == detection["run_id"],
        detection["run_id"].as_u64(),
        detection["run_attempt"].as_u64(),
        run["run_attempt"].as_u64(),
    )
}

/// Select a target from the original event and the provider used by both CI stages.
#[cfg(not(verus_keep_ghost))]
// verus-boundary 1c0652d6a753754707fa91a7b914d5ede73b8d96b466c8dc1966d858f71ceb05 Extract event-specific declarations and fixed provider bytes for integration_target.
pub fn registered_target<'a>(
    workflow: &'a Value,
    config: &Value,
    report: &Value,
    payload: &'a Value,
    bound: bool,
    read: impl FnOnce(&str) -> Result<(Vec<u8>, Value), String>,
) -> Result<&'a str, String> {
    let primary = text(workflow, "target_branch")?;
    let invalid = "E_BRANCH_CONTEXT: unregistered native integration target";
    let (target, key) = match report["event"].as_str() {
        Some("pull_request") => (
            text(&payload["pull_request"]["base"], "ref")?,
            "pull_request_branches",
        ),
        Some("push") => (
            text(payload, "ref")?
                .strip_prefix("refs/heads/")
                .ok_or(invalid)?,
            "push_branches",
        ),
        _ => return Err(invalid.into()),
    };
    if target == primary {
        return Ok(primary);
    }
    let prefix = text(workflow, "integration_prefix")?;
    let suffix = required_text(target.strip_prefix(prefix)).is_some();
    let ci = &config["canonical_check"]["inputs"]["ci"];
    let argv = ci["argv"].as_array().ok_or(invalid)?;
    if !bound
        || !suffix
        || ci["operation"] != "prepare.check.ci"
        || ci["tool"] != "chrono-ci"
        || argv.first().and_then(Value::as_str) != Some("check-inputs")
        || argv.get(1).and_then(Value::as_str) != Some("--config")
        || argv.iter().skip(3).any(|v| v == "--config")
    {
        return Err(invalid.into());
    }
    let path = argv.get(2).and_then(Value::as_str).ok_or(invalid)?;
    let (bytes, provider) = read(path)?;
    let collection = &provider["collection"];
    let listed = provider["schema"] == "chrono-github-units/v2"
        && collection["schema"] == "chrono-github-ci/v4"
        && collection[key]
            .as_array()
            .is_some_and(|branches| branches.iter().any(|v| v == target));
    if !verified_branch::integration_target(
        bound,
        suffix,
        listed,
        &crate::wire::sha256(&bytes),
        report["provider_sha256"].as_str(),
        report["detection"]["provider_sha256"].as_str(),
    ) {
        return Err(invalid.into());
    }
    Ok(target)
}

#[cfg(not(verus_keep_ghost))]
// verus-boundary 5df4856596e70d0a95a805af654347d6a9ee154652096168d60e4c92b89b5132 Read the original report and payload, resolve the candidate provider and query Git parents for the PR adapter.
pub(crate) fn native_round(
    req: &crate::wire::Request,
    reader: &facts::Reader,
    ctx: &Value,
    workflow: &Value,
    config: &Value,
) -> Result<NativeRound, String> {
    let prep = &req.observations["preparation"]["result"];
    let evidence = &prep["evidence"];
    use verified_branch::RoundSource;
    let source = verified_branch::round_source(
        prep["source"] == "ci",
        evidence["event"].as_str(),
        evidence["source"].as_str(),
        ctx.get("github_branch_publication").is_some(),
    );
    let push = match source {
        RoundSource::Local => return Ok(NativeRound::default()),
        RoundSource::MissingCi => {
            return Err("E_BRANCH_CONTEXT: published branch requires native CI preparation".into());
        }
        RoundSource::Push => true,
        RoundSource::Pull => false,
    };
    let original = |reference: &Value| -> Result<Value, String> {
        let raw: String =
            req.artifact(json!({"operation":"read-original","original":reference}))?;
        req.decode(raw.as_bytes())
    };
    let report =
        original(&json!({"path":evidence["report_path"],"sha256":evidence["report_sha256"]}))?;
    let payload = original(&evidence["payload"])?;
    if !verified_branch::replay_matches(
        evidence["event"] == report["event"],
        evidence["source"] == report["source"],
    ) {
        return Err("E_BRANCH_CONTEXT: native event differs from its report".into());
    }
    let target = registered_target(workflow, config, &report, &payload, reader.bound, |path| {
        let bytes: Vec<u8> =
            reader.call(json!({"op":"blob-bytes","commit":req.candidate.commit,"path":path}))?;
        let provider = req.decode(&bytes)?;
        Ok((bytes, provider))
    })?;
    if push {
        let target = native_push_target(ctx, &req.context.sha256, target, &report, &payload)?;
        return Ok(NativeRound {
            push_target: Some(target.into()),
            ..Default::default()
        });
    }
    let parents: Vec<String> =
        reader.call(json!({"op":"parents","commit":req.candidate.commit}))?;
    published_round(
        ctx,
        &req.context.sha256,
        target,
        &report,
        &payload,
        &parents,
    )
}

/// Fixed Git/context inputs only. No branch discovery, wall clock or commit-date inference.
#[cfg(not(verus_keep_ghost))]
// verus-boundary 04da4a51e4cbad9aaef6fbe7578ebdc0bea4b60e13c90f576c0fe3af74c3756e Open and close the native Git reader around the branch request.
pub fn branch(root: &Path, candidate: &str, ctx: &Value, w: &Value) -> Result<Value, String> {
    let reader = facts::Reader::legacy(root)?;
    let result = with_reader(&reader, candidate, ctx, w, &NativeRound::default());
    reader.finish()?;
    result
}
#[cfg(not(verus_keep_ghost))]
// verus-boundary b494e0b1d26ae92264e5acdc26ea3a756bf087761d4415f7432dacb5743325de Query Git endpoints and normalize JSON limits for integration_source, native age and commit_count_within_limit.
pub(crate) fn with_reader(
    reader: &facts::Reader,
    candidate: &str,
    ctx: &Value,
    w: &Value,
    round: &NativeRound,
) -> Result<Value, String> {
    let dev = text(ctx, "dev_tip")?;
    let fork = text(ctx, "fork_point")?;
    for oid in [candidate, dev, fork] {
        reader
            .verify_oid(oid)
            .map_err(|e| format!("E_HISTORY_MISSING: {e}"))?;
    }
    if !verified_branch::context_field_matches(ctx["base"].as_str(), dev) {
        return Err("E_BRANCH_CONTEXT: base/dev mismatch".into());
    }
    let source = text(ctx, "branch_ref")?;
    reader
        .call::<()>(json!({"op":"check-branch-name","branch":source}))
        .map_err(|e| format!("E_BRANCH_CONTEXT: invalid Git branch name: {e}"))?;
    let feature_prefix = text(w, "feature_prefix")?;
    let integration_prefix = text(w, "integration_prefix")?;
    let feature_matches = required_text(source.strip_prefix(feature_prefix)).is_some();
    let integration_matches = required_text(source.strip_prefix(integration_prefix)).is_some();
    let kind = verified_branch::integration_source(
        feature_matches,
        integration_matches,
        source == text(w, "target_branch")?,
        ctx.get("github_branch_publication").is_some(),
        round.published,
    )
    .ok_or("E_BRANCH_CONTEXT: missing or ambiguous registered source branch")?;
    let kind_name = match kind {
        SourceKind::Feature => "feature",
        SourceKind::Integration => "integration",
    };
    let age = round.age(ctx, w)?;
    let boundaries: Vec<String> = reader.call(json!({"op":"shallow-boundaries"}))?;
    let origin = if round.published {
        BranchHistoryOrigin::GitHubPublication(fork)
    } else {
        BranchHistoryOrigin::Worktree(fork)
    };
    let behind = history_distance(dev, candidate, origin, &boundaries, |request| {
        reader.call(request)
    })?;
    let count = w["staleness"]["max_behind_commits"]
        .as_f64()
        .filter(|v| v.is_finite() && *v >= 0.0)
        .ok_or("E_BRANCH_CONTEXT: invalid count threshold")?;
    // The JSON/floating-point threshold is an external input adapter. Once
    // validated and normalized, the admission decision is owned by Verus.
    let max_behind = count as usize;
    if !verified_branch::commit_count_within_limit(behind, max_behind) {
        return Err(format!(
            "E_BRANCH_STALE: behind={behind}; age_ns={}",
            age.whole_nanoseconds()
        ));
    }
    let mut state = json!({"kind":kind_name,"branch_ref":source,"fork_point":fork,"behind_commits":behind,"age_seconds":age.as_seconds_f64(),"branch_started_at":ctx["branch_started_at"],"observed_at":ctx["observed_at"]});
    if round.published {
        state["source"] = json!("github-branch-publication");
        if round.head_time.is_some() {
            state["head_publication"] =
                ctx["github_branch_publication"]["head_publication"].clone();
        }
    }
    Ok(state)
}

#[cfg(not(verus_keep_ghost))]
pub use crate::verified_branch::BranchHistoryOrigin;

/// Count commits behind the accepted base using the registered Git session.
#[cfg(not(verus_keep_ghost))]
// verus-boundary 7fe6d84bfb9a8410d442abc9fe1fdec295a71fcea9c5f65a478ecede7ea1e750 Query reachable differences for history_endpoints, passing the observations to reachable_from_tip, truncates_branch_history and fork_is_common.
pub fn history_distance(
    dev: &str,
    candidate: &str,
    origin: BranchHistoryOrigin<'_>,
    boundaries: &[String],
    mut query: impl FnMut(Value) -> Result<usize, String>,
) -> Result<usize, String> {
    let (fork, freshness_tip) = verified_branch::history_endpoints(origin, candidate);
    let mut difference = |include: &str, exclude: &str| {
        query(json!({"op":"reachable-difference-count", "include":include, "exclude":exclude}))
    };
    let mut contains =
        |tip: &str, commit: &str| difference(commit, tip).map(verified_branch::reachable_from_tip);
    for boundary in boundaries {
        if verified_branch::truncates_branch_history(
            contains(dev, boundary)?,
            contains(candidate, boundary)?,
            contains(fork, boundary)?,
        ) {
            return Err("E_HISTORY_MISSING: truncated ancestry beyond fork".into());
        }
    }
    if !verified_branch::fork_is_common(contains(dev, fork)?, contains(candidate, fork)?) {
        return Err("E_BRANCH_CONTEXT: fork is not a common ancestor".into());
    }
    difference(dev, freshness_tip)
}
