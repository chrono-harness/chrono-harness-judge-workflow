#![allow(unexpected_cfgs)]
#[cfg(verus_keep_ghost)]
use super::policy;
#[cfg(not(verus_keep_ghost))]
#[allow(dead_code)]
#[path = "../../judge-workflow/src/verified_branch.rs"]
mod policy;
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::vpanic as panic;

#[cfg(not(verus_keep_ghost))]
#[test]
fn mismatched_publications_do_not_invoke_the_serializer() {
    for (object, same) in [(false, true), (true, false)] {
        assert_eq!(
            policy::publication_bound(object, same, Some("actual"), || -> Result<String, u8> {
                panic!("invalid publication reached the serializer")
            }),
            Ok(false)
        );
    }
}

verus! {
#[cfg_attr(not(verus_keep_ghost), test)]
fn publication_digest_requires_an_identical_original_and_preserves_the_first_error() {
    use policy::publication_bound;
    let failed = || -> (r: Result<String, u8>) ensures r == Err(7u8) { Err(7u8) };
    let good = || -> (r: Result<String, u8>)
        ensures r.is_ok() && r.unwrap()@ == "actual"@
    { Ok("actual".to_string()) };
    if !matches!(publication_bound(false, true, None, failed), Ok(false)) { panic!(); }
    if !matches!(publication_bound(true, false, Some("actual"), failed), Ok(false)) { panic!(); }
    if !matches!(publication_bound(true, true, None, failed), Err(7)) { panic!(); }
    if !matches!(publication_bound(true, true, None, good), Ok(false)) { panic!(); }
    if !matches!(publication_bound(true, true, Some("other"), good), Ok(false)) { panic!(); }
    if !matches!(publication_bound(true, true, Some("actual"), good), Ok(true)) { panic!(); }
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn fork_names_may_match_but_only_a_distinct_same_repository_event_refreshes_time() {
    use policy::{publication_target, head_clock_allowed};
    if !publication_target(true, false, Some(1), Some(2)) { panic!(); }
    if publication_target(true, true, Some(1), Some(2)) { panic!(); }
    if publication_target(false, true, Some(0), Some(2)) { panic!(); }
    if !head_clock_allowed(true, true, true, true, false, Some(3), Some(2), Some(1)) { panic!(); }
    if head_clock_allowed(false, true, true, true, false, Some(3), Some(2), Some(1)) { panic!(); }
    if head_clock_allowed(true, true, true, true, false, Some(1), Some(2), Some(1)) { panic!(); }
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn verified_round_kind_cannot_extend_a_contribution_lifetime() {
    use policy::{Lifetime, distance_allowed, freshness_age, lifetime};
    let k = Some("integration");
    let local = lifetime(k,false,true,false,false,false,false,true);
    let native = lifetime(k,false,true,false,true,true,true,true);
    let fork = lifetime(k,false,true,false,true,true,false,true);
    let feature = lifetime(k,true,false,false,true,true,true,true);
    let forged = lifetime(k,false,true,false,true,false,true,true);
    if !distance_allowed(local,4,3) || !distance_allowed(native,4,3)
        || distance_allowed(fork,4,3) || distance_allowed(feature,4,3)
        || distance_allowed(forged,4,3) { panic!(); }
    if freshness_age(Lifetime::Contribution,25,1) != 25
        || freshness_age(Lifetime::LongLived,25,1) != 1 { panic!(); }
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn original_event_and_ci_source_determine_the_evidence_needed() {
    use policy::{RoundSource, round_source};
    if !matches!(round_source(false, None, None, false), RoundSource::Local) { panic!(); }
    if !matches!(round_source(false, Some("push"), Some("push-before-after"), true),
        RoundSource::MissingCi) { panic!(); }
    if !matches!(round_source(true, Some("push"), Some("push-before-after"), false),
        RoundSource::Push) { panic!(); }
    if !matches!(round_source(true, Some("pull_request"), Some("pr-workflow-merge-tree"), true),
        RoundSource::Pull) { panic!(); }
    if policy::replay_matches(true, false) || policy::replay_matches(false, true) { panic!(); }
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn detection_can_precede_but_never_follow_the_current_attempt() {
    if !policy::native_run_matches(true, true, Some(42), Some(1), Some(2)) { panic!(); }
    if !policy::native_run_matches(true, true, Some(42), Some(2), Some(2)) { panic!(); }
    if policy::native_run_matches(true, true, Some(42), Some(3), Some(2)) { panic!(); }
    if policy::native_run_matches(true, true, Some(42), Some(0), Some(1)) { panic!(); }
    if policy::native_run_matches(true, true, Some(0), Some(1), Some(1)) { panic!(); }
    if policy::native_run_matches(true, false, Some(42), Some(1), Some(1)) { panic!(); }
    if policy::native_run_matches(false, true, Some(42), Some(1), Some(1)) { panic!(); }
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn only_a_consistent_publication_supplies_a_head_timestamp() {
    if !policy::producer_consistent(false, false, true) { panic!(); }
    if !policy::producer_consistent(true, true, true) { panic!(); }
    if policy::producer_consistent(false, true, true) { panic!(); }
    if policy::producer_consistent(true, true, false) { panic!(); }
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn admission_observation_is_between_birth_and_landing() {
    if !policy::ordered_admission(1,1,3) || !policy::ordered_admission(1,3,3) { panic!(); }
    if policy::ordered_admission(1,0,3) || policy::ordered_admission(1,4,3) { panic!(); }
}
}

#[cfg(not(verus_keep_ghost))]
use chrono_judge_workflow::check_observation_age;
#[cfg(not(verus_keep_ghost))]
use serde_json::{Value, json};

#[cfg(not(verus_keep_ghost))]
fn check(observed: &str, hours: Value) -> Result<(), (u8, String)> {
    let request = json!({
        "context": {
            "branch_started_at": "2026-01-01T00:00:00Z",
            "observed_at": observed,
        },
        "workflow": {"staleness": {"max_age_hours": hours}},
    });
    check_observation_age(serde_json::to_vec(&request).unwrap().as_slice())
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn accepts_exact_boundary_and_reports_the_original_stale_age() {
    let untrusted = json!({"branch_started_at":"2026-12-12T19:23:16Z",
        "observed_at":"2026-12-14T15:29:58Z",
        "github_branch_publication":{"head_publication":{"published_at":"2026-12-14T15:29:51Z"}}});
    assert_eq!(
        chrono_judge_workflow::observation_age(
            &untrusted,
            &json!({"staleness":{"max_age_hours":24}})
        )
        .unwrap_err(),
        "E_BRANCH_STALE: age_ns=158802000000000"
    );
    assert_eq!(check("2026-01-01T00:30:00Z", json!(0.5)), Ok(()));
    assert_eq!(
        check("2026-01-01T00:30:00.000000001Z", json!(0.5)),
        Err((1, "E_BRANCH_STALE: age_ns=1800000000001".into()))
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn long_lived_sources_preserve_branch_age_but_expire_the_observation() {
    let workflow = json!({"feature_prefix":"feature/", "integration_prefix":"integration/",
        "target_branch":"dev","staleness":{"max_age_hours":24}});
    let context = json!({"run_kind":"integration","branch_ref":"integration/release/next",
        "branch_started_at":"2026-01-01T00:00:00Z","observed_at":"2026-01-02T01:00:00Z"});
    let check = |ctx: &Value, policy: &Value| {
        let request = json!({"context":ctx,"workflow":policy});
        check_observation_age(serde_json::to_vec(&request).unwrap().as_slice())
    };
    assert_eq!(check(&context, &workflow), Ok(()));
    let timed = |n: &str| {
        let request = json!({"context":context,"workflow":workflow,"current_observation":{"unix_timestamp_nanos":n}});
        check_observation_age(serde_json::to_vec(&request).unwrap().as_slice())
    };
    assert_eq!(timed("1767402000000000000"), Ok(()));
    assert_eq!(timed("1767402000000000001").unwrap_err().0, 1);
    assert_eq!(timed("1767315599999999999").unwrap_err().0, 2);
    assert_eq!(timed("invalid").unwrap_err().0, 2);
    let at = |n: &str| {
        chrono_judge_workflow::current_observation_age(
            &context,
            &workflow,
            &json!({"unix_timestamp_nanos":n}),
        )
    };
    assert_eq!(at("1767402000000000000").unwrap().whole_hours(), 49);
    assert_eq!(
        at("1767402000000000001").unwrap_err(),
        "E_BRANCH_STALE: age_ns=86400000000001"
    );
    for (field, value) in [
        ("branch_ref", json!("feature/release")),
        ("branch_ref", json!("integration/")),
        ("branch_ref", json!("integration//other")),
        ("branch_ref", Value::Null),
        ("run_kind", json!("delivery")),
        (
            "github_branch_publication",
            json!({"repository":"org/a","target_repository":"org/a"}),
        ),
    ] {
        let mut ctx = context.clone();
        ctx[field] = value;
        assert_eq!(check(&ctx, &workflow).unwrap_err().0, 1, "{ctx}");
    }
    for (field, value) in [
        ("target_branch", context["branch_ref"].clone()),
        ("feature_prefix", json!("integration/")),
        ("feature_prefix", Value::Null),
        ("integration_prefix", json!("integration-")),
    ] {
        let mut policy = workflow.clone();
        policy[field] = value;
        assert_eq!(check(&context, &policy).unwrap_err().0, 1, "{policy}");
    }
    let mut invalid = context.clone();
    invalid["observed_at"] = json!("2025-12-31T23:59:59Z");
    assert_eq!(check(&invalid, &workflow).unwrap_err().0, 2);
    let mut invalid = workflow.clone();
    invalid["staleness"]["max_age_hours"] = json!(-1);
    assert_eq!(check(&context, &invalid).unwrap_err().0, 2);
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn distinguishes_invalid_context_from_staleness() {
    for (time, hours, message) in [
        ("2025-12-31T23:59:59Z", json!(1), "negative age"),
        ("2026-01-01T01:00:00+01:00", json!(1), "time must be UTC"),
        ("2026-01-01T00:00:00Z", json!(-1), "invalid age threshold"),
    ] {
        assert_eq!(
            check(time, hours),
            Err((2, format!("E_BRANCH_CONTEXT: {message}")))
        );
    }
    assert_eq!(
        check_observation_age(b"{}".as_slice()),
        Err((2, "E_BRANCH_CONTEXT: missing observed_at".into()))
    );
    let (code, message) = check_observation_age(b"[] trailing".as_slice()).unwrap_err();
    assert_eq!(code, 2);
    assert!(message.starts_with("E_BRANCH_CONTEXT: invalid observation request:"));
}

#[cfg(not(verus_keep_ghost))]
fn integration_target<'a>(
    report: &Value,
    payload: &'a Value,
    bound: bool,
) -> Result<&'a str, String> {
    let config = json!({"canonical_check":{"inputs":{"ci":{
        "operation":"prepare.check.ci","tool":"chrono-ci",
        "argv":["check-inputs","--config","custom/ci.json"]
    }}}});
    static POLICY: std::sync::LazyLock<Value> = std::sync::LazyLock::new(|| {
        json!({
            "target_branch":"dev","integration_prefix":"integration-"
        })
    });
    chrono_judge_workflow::registered_target(&POLICY, &config, report, payload, bound, |path| {
        assert_eq!(path, "custom/ci.json");
        let bytes = provider_bytes();
        let doc = serde_json::from_slice(&bytes).unwrap();
        Ok((bytes, doc))
    })
}

#[cfg(not(verus_keep_ghost))]
fn provider_bytes() -> Vec<u8> {
    serde_json::to_vec(&json!({"schema":"chrono-github-units/v2","collection":{
        "schema":"chrono-github-ci/v4",
        "pull_request_branches":["integration-tests","integration-pr","main","integration-"],
        "push_branches":["integration-tests","integration-push","main","integration-"]
    }}))
    .unwrap()
}

#[cfg(not(verus_keep_ghost))]
fn bind_provider(report: &mut Value) {
    use sha2::{Digest, Sha256};
    let digest = hex::encode(Sha256::digest(provider_bytes()));
    report["provider_sha256"] = json!(digest);
    report["detection"]["provider_sha256"] = json!(digest);
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn target_selection_reads_only_one_unambiguous_provider() {
    use chrono_judge_workflow::registered_target;
    let workflow = json!({"target_branch":"dev","integration_prefix":"integration-"});
    let report = json!({"event":"push"});
    let push = json!({"ref":"refs/heads/integration-tests"});
    let invalid = "E_BRANCH_CONTEXT: unregistered native integration target";
    let forbidden = |_: &str| panic!("unexpected provider read");
    let primary = json!({"ref":"refs/heads/dev"});
    assert_eq!(
        registered_target(&workflow, &Value::Null, &report, &primary, false, forbidden),
        Ok("dev")
    );
    let config = |args: Value| {
        json!({"canonical_check":{"inputs":{"ci":{
            "operation":"prepare.check.ci","tool":"chrono-ci","argv":args
        }}}})
    };
    for args in [
        json!(["check-inputs", "--config"]),
        json!(["check-inputs", "--config", false]),
        json!(["check-inputs", "--config", "path", "--config", "other"]),
        json!(["check-inputs", "--other", "path"]),
        json!(["detect", "--config", "path"]),
    ] {
        assert_eq!(
            registered_target(&workflow, &config(args), &report, &push, true, forbidden),
            Err(invalid.into())
        );
    }
    let good = config(json!(["check-inputs", "--config", "path", "--other"]));
    assert_eq!(
        registered_target(&workflow, &good, &report, &push, true, |path| {
            assert_eq!(path, "path");
            Err("missing provider".into())
        }),
        Err("missing provider".into())
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn native_target_requires_the_exact_event_list_and_both_original_digests() {
    for (event, other) in [
        ("push", "integration-pr"),
        ("pull_request", "integration-push"),
    ] {
        let mut report = json!({"event":event,"detection":{}});
        bind_provider(&mut report);
        let payload = |name: &str| json!({"ref":format!("refs/heads/{name}"),"pull_request":{"base":{"ref":name}}});
        for target in [
            other,
            "integration-",
            "integration-missing",
            "integration-tests/x",
            "main",
        ] {
            assert!(
                integration_target(&report, &payload(target), true).is_err(),
                "{event} {target}"
            );
        }
        assert_eq!(
            integration_target(&report, &payload("dev"), false),
            Ok("dev")
        );
        let original = payload("integration-tests");
        assert!(integration_target(&report, &original, false).is_err());
        for field in ["/provider_sha256", "/detection/provider_sha256"] {
            let mut altered = report.clone();
            *altered.pointer_mut(field).unwrap() = json!("wrong");
            assert!(integration_target(&altered, &original, true).is_err());
        }
    }
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn integration_namespace_requires_two_lists_and_original_provider_bytes() {
    use sha2::{Digest, Sha256};
    let config = json!({"canonical_check":{"inputs":{"ci":{
        "operation":"prepare.check.ci","tool":"chrono-ci",
        "argv":["check-inputs","--config","ci.json"]
    }}}});
    let workflow = json!({"target_branch":"dev","integration_prefix":"integration/"});
    let provider = json!({"schema":"chrono-github-units/v2","collection":{
        "schema":"chrono-github-ci/v4","push_branches":["dev","integration/**"],
        "pull_request_branches":["dev","integration/**"]
    }});
    for event in ["push", "pull_request"] {
        let check = |target: &str, doc: &Value, mismatch: Option<&str>| {
            let payload = json!({"ref":format!("refs/heads/{target}"),"pull_request":{"base":{"ref":target}}});
            let bytes = serde_json::to_vec(doc).unwrap();
            let digest = hex::encode(Sha256::digest(&bytes));
            let mut report = json!({"event":event,"provider_sha256":digest,
                "detection":{"provider_sha256":digest}});
            if let Some(field) = mismatch {
                *report.pointer_mut(field).unwrap() = json!("changed");
            }
            let mut reads = 0;
            let selected = chrono_judge_workflow::registered_target(
                &workflow,
                &config,
                &report,
                &payload,
                true,
                |path| {
                    assert_eq!(path, "ci.json");
                    reads += 1;
                    Ok((bytes, doc.clone()))
                },
            );
            assert!(reads <= 1);
            selected.is_ok_and(|name| name == target)
        };
        let target = "integration/release/next";
        assert!(check(target, &provider, None));
        for field in ["/provider_sha256", "/detection/provider_sha256"] {
            assert!(!check(target, &provider, Some(field)));
        }
        for name in [
            "feature/a",
            "integration/",
            "integration//a",
            "integration/a/",
            "integration/**",
            "integration/.hidden",
            "integration/a.lock/b",
            "integration/../bad",
            "integration/a@{b",
            "integration/a?",
            "integration/a.",
        ] {
            assert!(!check(name, &provider, None), "{name}");
        }
        for key in ["push_branches", "pull_request_branches"] {
            let mut wrong = provider.clone();
            wrong["collection"][key] = json!(["**", "feature/**", "integration/*"]);
            assert!(!check(target, &wrong, None));
        }
        assert!(!check(target, &provider["collection"], None));
    }
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn native_push_binds_the_report_and_event_to_the_requested_range() {
    use chrono_judge_workflow::native_push_target;
    let ctx = json!({"schema_version":2,"operation":"validate.delta","run_kind":"push",
        "base":"before","dev_tip":"before","candidate":"after","retained_inputs":"registered.json"});
    let payload = json!({"repository":{"full_name":"host/books"},"ref":"refs/heads/dev",
        "before":"before","after":"after","created":false,"deleted":false,"forced":false});
    let report = json!({"schema":"chrono-ci-inputs/v1","source":"push-before-after","event":"push",
        "initial":false,"base":"before","candidate":"after","event_head":"after",
        "full_context":{"semantic_digest":"context"},
        "detection":{"schema":"chrono-ci-detection/v2","repository":"host/books",
            "event":"push","source":"push-before-after","initial":false,"base":"before",
            "candidate":"after","event_head":"after"}});
    let admit = |ctx: &Value, report: &Value, payload: &Value| {
        native_push_target(ctx, "context", "dev", report, payload)
    };
    assert_eq!(admit(&ctx, &report, &payload), Ok("dev"));
    let mut forced = payload.clone();
    forced["forced"] = json!(true);
    assert_eq!(admit(&ctx, &report, &forced), Ok("dev"));

    let mut registered = report.clone();
    bind_provider(&mut registered);
    let mut push = payload.clone();
    push["ref"] = json!("refs/heads/integration-tests");
    let target = integration_target(&registered, &push, true).unwrap();
    assert_eq!(
        native_push_target(&ctx, "context", target, &registered, &push),
        Ok("integration-tests")
    );
    for key in ["before", "after", "ref", "created", "deleted"] {
        let mut changed = push.clone();
        changed[key] = Value::Null;
        assert!(native_push_target(&ctx, "context", target, &registered, &changed).is_err());
    }

    for (original, paths) in [
        (&ctx, &["/operation", "/run_kind", "/dev_tip"][..]),
        (
            &report,
            &[
                "/schema",
                "/event",
                "/source",
                "/initial",
                "/base",
                "/candidate",
                "/event_head",
                "/full_context/semantic_digest",
                "/detection/schema",
                "/detection/event",
                "/detection/source",
                "/detection/initial",
                "/detection/base",
                "/detection/candidate",
                "/detection/event_head",
                "/detection/repository",
            ],
        ),
        (
            &payload,
            &[
                "/repository/full_name",
                "/ref",
                "/before",
                "/after",
                "/created",
                "/deleted",
            ],
        ),
    ] {
        for path in paths {
            let mut changed = original.clone();
            *changed.pointer_mut(path).unwrap() = Value::Null;
            let result = if std::ptr::eq(original, &ctx) {
                admit(&changed, &report, &payload)
            } else if std::ptr::eq(original, &report) {
                admit(&ctx, &changed, &payload)
            } else {
                admit(&ctx, &report, &changed)
            };
            assert!(result.is_err(), "{path}");
        }
    }
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn published_branch_is_bound_to_the_pull_merge() {
    use chrono_judge_workflow::published_round;
    use sha2::{Digest, Sha256};
    let target = "host/books";
    let publication = json!({"repository":"writer/books", "target_repository":target,
        "source_ref":"feat/ordinary", "target_ref":"main", "first_remote_commit":"first",
        "published_at":"2026-12-02T01:00:00Z", "target_commit":"target-before-birth",
        "target_activity":1,"publication_activity":2});
    let digest = hex::encode(Sha256::digest(serde_json::to_vec(&publication).unwrap()));
    let ctx = json!({"base":"base","candidate":"merge","branch_ref":"feat/ordinary","fork_point":"fork",
        "branch_started_at":"2026-12-02T01:00:00Z","observed_at":"2026-12-02T03:00:00Z",
        "run_kind":"integration","github_branch_publication":publication});
    let origin = json!({"branch_ref":"feat/ordinary","fork_point":"fork","source_head":"first",
        "source_context_sha256":digest,"run_kind":"integration","publication":publication,
        "branch_started_at":"2026-12-02T01:00:00Z"});
    let run = json!({"repository":target,"run_id":42,"run_attempt":2});
    let observation = json!({"origin":origin,"observed_at":ctx["observed_at"]});
    let mut report = json!({"schema":"chrono-ci-inputs/v1","event":"pull_request",
        "source":"pr-workflow-merge-tree","base":"base","candidate":"merge","event_head":"source",
        "initial":false,"full_context":{"semantic_digest":"ctx"},"native_run":run});
    let mut detection = report.clone();
    detection["schema"] = json!("chrono-ci-detection/v2");
    detection
        .as_object_mut()
        .unwrap()
        .extend(run.as_object().unwrap().clone());
    detection["worktree_observation"] = observation;
    report["detection"] = detection;
    let payload = json!({"repository":{"full_name":target},"pull_request":{"number":3,
        "base":{"ref":"main","repo":{"full_name":target}},
        "head":{"ref":"feat/ordinary","repo":{"full_name":"writer/books"},"sha":"source"}}});
    let parents = ["base".to_string(), "source".to_string()];
    let mut pr = payload.clone();
    pr["pull_request"]["base"]["ref"] = json!("integration-tests");
    let mut bound = report.clone();
    bind_provider(&mut bound);
    let registered = integration_target(&bound, &pr, true).unwrap();
    assert!(published_round(&ctx, "ctx", registered, &bound, &pr, &parents).is_err());
    let mut merge = ctx.clone();
    merge["github_branch_publication"]["target_ref"] = json!(registered);
    let publication = &merge["github_branch_publication"];
    let recorded = &mut bound["detection"]["worktree_observation"]["origin"];
    recorded["publication"] = publication.clone();
    recorded["source_context_sha256"] = json!(hex::encode(Sha256::digest(
        serde_json::to_vec(publication).unwrap()
    )));
    assert!(published_round(&merge, "ctx", registered, &bound, &pr, &parents).is_ok());
    assert!(published_round(&merge, "ctx", registered, &bound, &pr, &parents[..1]).is_err());
    // Digest-valid detector evidence must still describe this head and its original base.
    let fixed = |change: &str, replacement: Value| {
        let mut context = ctx.clone();
        let mut input = report.clone();
        let mut event = payload.clone();
        context["fork_point"] = json!("base");
        context["branch_started_at"] = json!("2026-11-30T06:53:18Z");
        let branch = &mut context["github_branch_publication"];
        branch["repository"] = json!(target);
        branch["published_at"] = json!("2026-11-30T06:53:18Z");
        branch["target_commit"] = json!("base");
        branch["head_publication"] =
            json!({"activity":3,"head":"source","published_at":"2026-12-02T02:59:53Z"});
        *branch.pointer_mut(change).unwrap() = replacement;
        let recorded = &mut input["detection"]["worktree_observation"]["origin"];
        recorded["fork_point"] = json!("base");
        recorded["branch_started_at"] = json!("2026-11-30T06:53:18Z");
        recorded["publication"] = branch.clone();
        recorded["source_context_sha256"] = json!(hex::encode(Sha256::digest(
            serde_json::to_vec(branch).unwrap()
        )));
        event["pull_request"]["head"]["repo"]["full_name"] = json!(target);
        let policy = json!({"staleness":{"max_age_hours":24}});
        published_round(&context, "ctx", "main", &input, &event, &parents)?.age(&context, &policy)
    };
    {
        let time = fixed("/head_publication/head", json!("source")).unwrap();
        assert_eq!(time.whole_seconds(), 7);
        for (path, bad) in [
            ("/head_publication/head", json!("different")),
            ("/head_publication/activity", json!(0)),
            ("/head_publication/activity", json!(2)),
            (
                "/head_publication/published_at",
                json!("2026-11-30T06:53:17Z"),
            ),
            (
                "/head_publication/published_at",
                json!("2026-12-02T03:00:01Z"),
            ),
            ("/target_commit", json!("older")),
            ("/head_publication", Value::Null),
        ] {
            assert!(fixed(path, bad).is_err(), "{path}");
        }
    }
    let at = "/head_publication/published_at";
    assert_eq!(
        fixed(at, json!("2026-12-01T03:00:00Z"))
            .unwrap()
            .whole_hours(),
        24
    );
    assert_eq!(
        fixed(at, json!("2026-12-01T02:59:59.999999999Z")).unwrap_err(),
        "E_BRANCH_STALE: age_ns=86400000000001"
    );
    let ordinary = published_round(&ctx, "ctx", "main", &report, &payload, &parents).unwrap();
    for repository in [target, "writer/books"] {
        let mut context = ctx.clone();
        let mut input = report.clone();
        let mut event = payload.clone();
        context["branch_ref"] = json!("integration/release");
        let publication = &mut context["github_branch_publication"];
        publication["source_ref"] = json!("integration/release");
        publication["repository"] = json!(repository);
        let recorded = &mut input["detection"]["worktree_observation"]["origin"];
        recorded["branch_ref"] = json!("integration/release");
        recorded["publication"] = publication.clone();
        recorded["source_context_sha256"] = json!(hex::encode(Sha256::digest(
            serde_json::to_vec(publication).unwrap()
        )));
        event["pull_request"]["head"]["ref"] = json!("integration/release");
        event["pull_request"]["head"]["repo"]["full_name"] = json!(repository);
        let workflow = json!({"target_branch":"main","integration_prefix":"integration/",
            "feature_prefix":"feat/","staleness":{"max_age_hours":1}});
        let round = published_round(&context, "ctx", "main", &input, &event, &parents).unwrap();
        let age = round.age(&context, &workflow);
        if repository == target {
            assert_eq!(age.unwrap().whole_hours(), 2);
        } else {
            assert_eq!(age.unwrap_err(), "E_BRANCH_STALE: age_ns=7200000000000");
        }
    }
    let extra = ["base".into(), "source".into(), "extra".into()];
    assert!(published_round(&ctx, "ctx", "main", &report, &payload, &extra).is_err());
    let mut missing = report.clone();
    missing["detection"]["worktree_observation"]["origin"]["run_kind"] = Value::Null;
    assert_eq!(
        published_round(&ctx, "ctx", "main", &missing, &payload, &parents).unwrap_err(),
        "E_BRANCH_CONTEXT: detector's publication differs from its original branch and target"
    );
    let mut empty = ctx.clone();
    let mut changed = report.clone();
    let publication = &mut empty["github_branch_publication"];
    publication["target_commit"] = json!("");
    let original = &mut changed["detection"]["worktree_observation"]["origin"];
    original["publication"] = publication.clone();
    original["source_context_sha256"] = json!(hex::encode(Sha256::digest(
        serde_json::to_vec(publication).unwrap()
    )));
    assert_eq!(
        published_round(&empty, "ctx", "main", &changed, &payload, &parents).unwrap_err(),
        "E_BRANCH_CONTEXT: detector's publication differs from its original branch and target"
    );
    assert_eq!(
        ordinary
            .age(&ctx, &json!({"staleness":{"max_age_hours":1}}))
            .unwrap_err(),
        "E_BRANCH_STALE: age_ns=7200000000000"
    );
    assert!(published_round(&ctx, "ctx", "other", &report, &payload, &parents).is_err());
    assert!(published_round(&ctx, "other", "main", &report, &payload, &parents).is_err());
    assert!(published_round(&ctx, "ctx", "main", &report, &payload, &parents[..1]).is_err());
    assert!(
        published_round(
            &ctx,
            "ctx",
            "main",
            &report,
            &payload,
            &["source".into(), "base".into()]
        )
        .is_err()
    );
    for (path, other) in [
        ("/detection/repository", json!("other/repo")),
        ("/native_run/repository", json!("unrelated/repo")),
        ("/native_run/run_attempt", Value::Null),
        ("/detection/run_attempt", json!(0)),
        ("/detection/run_attempt", json!(3)),
        ("/detection/run_id", json!(9)),
        ("/detection/candidate", json!("other")),
        (
            "/detection/worktree_observation/origin/source_context_sha256",
            json!("changed"),
        ),
        (
            "/detection/worktree_observation/origin/publication",
            Value::Null,
        ),
        (
            "/detection/worktree_observation/origin/publication/source_ref",
            json!("feat/unrelated"),
        ),
        (
            "/detection/worktree_observation/origin/source_head",
            json!("rebased-source"),
        ),
    ] {
        let mut changed = report.clone();
        *changed.pointer_mut(path).unwrap() = other;
        assert!(
            published_round(&ctx, "ctx", "main", &changed, &payload, &parents).is_err(),
            "{path}"
        );
    }
    for path in [
        "/repository/full_name",
        "/pull_request/base/repo/full_name",
        "/pull_request/head/ref",
        "/pull_request/head/repo/full_name",
        "/pull_request/head/sha",
    ] {
        let mut changed = payload.clone();
        *changed.pointer_mut(path).unwrap() = json!("other");
        assert!(
            published_round(&ctx, "ctx", "main", &report, &changed, &parents).is_err(),
            "{path}"
        );
    }
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn history_stops_at_the_first_failed_query_in_both_rounds() {
    use chrono_judge_workflow::{BranchHistoryOrigin, history_distance};
    let boundaries = ["first".to_owned(), "second".to_owned()];
    for (origin, tip) in [
        (BranchHistoryOrigin::Worktree("fork"), "fork"),
        (BranchHistoryOrigin::GitHubPublication("fork"), "candidate"),
    ] {
        let expected = [
            ("first", "dev"),
            ("first", "candidate"),
            ("first", "fork"),
            ("second", "dev"),
            ("second", "candidate"),
            ("second", "fork"),
            ("fork", "dev"),
            ("fork", "candidate"),
            ("dev", tip),
        ];
        for stop in 0..=expected.len() {
            let mut index = 0;
            let result = history_distance("dev", "candidate", origin, &boundaries, |request| {
                let (include, exclude) = expected[index];
                assert_eq!(
                    request,
                    serde_json::json!({
                        "op": "reachable-difference-count", "include": include, "exclude": exclude,
                    })
                );
                index += 1;
                if index - 1 == stop {
                    Err(format!("query {stop}"))
                } else if index == expected.len() {
                    Ok(7)
                } else {
                    Ok(0)
                }
            });
            assert_eq!(index, (stop + 1).min(expected.len()));
            if stop == expected.len() {
                assert_eq!(result, Ok(7));
            } else {
                assert_eq!(result, Err(format!("query {stop}")));
            }
        }
    }
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn branch_history_queries_compare_all_reachable_commits_on_the_registered_endpoints() {
    use chrono_judge_workflow::{BranchHistoryOrigin, history_distance};
    // dev merged two parents after fork, candidate follows the left parent.
    let reachable = |tip: &str| -> Result<&[&str], String> {
        Ok(match tip {
            "old" => &["old"],
            "fork" => &["old", "fork"],
            "left" => &["old", "fork", "left"],
            "candidate" => &["old", "fork", "left", "candidate"],
            "merge" => &["old", "fork", "left", "right", "dev", "candidate", "merge"],
            "dev" => &["old", "fork", "left", "right", "dev"],
            "other" => &["other"],
            _ => return Err("missing fixed commit".into()),
        })
    };
    let query = |request: Value| {
        assert_eq!(request["op"], "reachable-difference-count");
        let include = reachable(request["include"].as_str().unwrap())?;
        let exclude = reachable(request["exclude"].as_str().unwrap())?;
        Ok(include.iter().filter(|id| !exclude.contains(id)).count())
    };
    let distance = |candidate, origin, shallow: &[&str]| {
        let boundaries = shallow.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        history_distance("dev", candidate, origin, &boundaries, query)
    };
    let check = |fork, shallow: &[&str]| {
        distance("candidate", BranchHistoryOrigin::Worktree(fork), shallow)
    };
    let published = BranchHistoryOrigin::GitHubPublication("fork");
    assert_eq!(distance("merge", published, &[]), Ok(0));
    assert_eq!(distance("candidate", published, &[]), Ok(2));
    assert_eq!(
        distance("merge", published, &["left"]).unwrap_err(),
        "E_HISTORY_MISSING: truncated ancestry beyond fork"
    );
    assert_eq!(
        distance(
            "merge",
            BranchHistoryOrigin::GitHubPublication("other"),
            &[]
        )
        .unwrap_err(),
        "E_BRANCH_CONTEXT: fork is not a common ancestor"
    );
    assert_eq!(check("fork", &["old", "fork", "other"]), Ok(3));
    assert_eq!(
        check("other", &[]).unwrap_err(),
        "E_BRANCH_CONTEXT: fork is not a common ancestor"
    );
    for tip in ["left", "candidate", "dev"] {
        assert_eq!(
            check("fork", &[tip]).unwrap_err(),
            "E_HISTORY_MISSING: truncated ancestry beyond fork"
        );
    }
    assert_eq!(
        check("fork", &["missing"]).unwrap_err(),
        "missing fixed commit"
    );
}
