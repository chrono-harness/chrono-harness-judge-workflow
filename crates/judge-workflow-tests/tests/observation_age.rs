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

verus! {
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
    fn admit<'a>(ctx: &Value, report: &Value, payload: &'a Value) -> Result<&'a str, String> {
        let workflow = json!({"target_branch":"dev","release_branch":"main"});
        native_push_target(ctx, "context", &workflow, report, payload)
    }
    assert_eq!(admit(&ctx, &report, &payload), Ok("dev"));
    let mut forced = payload.clone();
    forced["forced"] = json!(true);
    assert_eq!(admit(&ctx, &report, &forced), Ok("dev"));
    let single = json!({"target_branch":"dev"});
    assert_eq!(
        native_push_target(&ctx, "context", &single, &report, &payload),
        Ok("dev")
    );
    let mut release = payload.clone();
    release["ref"] = json!("refs/heads/main");
    assert!(native_push_target(&ctx, "context", &single, &report, &release).is_err());
    assert_eq!(admit(&ctx, &report, &release), Ok("main"));
    for bad in [
        "refs/heads/other",
        "refs/tags/main",
        "main",
        "refs/heads/Main",
    ] {
        let mut unknown = release.clone();
        unknown["ref"] = json!(bad);
        assert!(admit(&ctx, &report, &unknown).is_err(), "{bad}");
    }
    for field in ["before", "after"] {
        let mut changed = release.clone();
        changed[field] = json!("other");
        assert!(admit(&ctx, &report, &changed).is_err(), "{field}");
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
    let workflow = json!({"target_branch":"dev","release_branch":"main"});
    let publication_check = |repo: &str, source: &str, base: &str| {
        let mut context = ctx.clone();
        let mut input = report.clone();
        let mut event = payload.clone();
        context["branch_ref"] = json!(source);
        let branch = &mut context["github_branch_publication"];
        branch["repository"] = json!(repo);
        branch["source_ref"] = json!(source);
        branch["target_ref"] = json!(base);
        let recorded = &mut input["detection"]["worktree_observation"]["origin"];
        recorded["branch_ref"] = json!(source);
        recorded["publication"] = branch.clone();
        recorded["source_context_sha256"] = json!(hex::encode(Sha256::digest(
            serde_json::to_vec(branch).unwrap()
        )));
        event["pull_request"]["base"]["ref"] = json!(base);
        event["pull_request"]["head"]["ref"] = json!(source);
        event["pull_request"]["head"]["repo"]["full_name"] = json!(repo);
        published_round(&context, "ctx", &workflow, &input, &event, &parents)
    };
    for (source, base) in [("main", "dev"), ("dev", "main")] {
        assert!(
            publication_check(target, source, base).is_err(),
            "{source} -> {base}"
        );
        publication_check("writer/books", source, base).unwrap();
        publication_check("writer/books", base, base).unwrap();
        publication_check(target, "feature/ok", base).unwrap();
    }
    assert!(publication_check(target, "feature/ok", "other").is_err());
    let mut wrong_base = payload.clone();
    wrong_base["pull_request"]["base"]["ref"] = json!("dev");
    assert!(published_round(&ctx, "ctx", &workflow, &report, &wrong_base, &parents).is_err());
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
        published_round(&context, "ctx", &workflow, &input, &event, &parents)?
            .age(&context, &policy)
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
    let ordinary = published_round(&ctx, "ctx", &workflow, &report, &payload, &parents).unwrap();
    assert_eq!(
        ordinary
            .age(&ctx, &json!({"staleness":{"max_age_hours":1}}))
            .unwrap_err(),
        "E_BRANCH_STALE: age_ns=7200000000000"
    );
    let single = json!({"target_branch":"dev"});
    assert!(published_round(&ctx, "ctx", &single, &report, &payload, &parents).is_err());
    published_round(
        &ctx,
        "ctx",
        &json!({"target_branch":"main"}),
        &report,
        &payload,
        &parents,
    )
    .unwrap();
    assert!(published_round(&ctx, "other", &workflow, &report, &payload, &parents).is_err());
    assert!(published_round(&ctx, "ctx", &workflow, &report, &payload, &parents[..1]).is_err());
    assert!(
        published_round(
            &ctx,
            "ctx",
            &workflow,
            &report,
            &payload,
            &["source".into(), "base".into()]
        )
        .is_err()
    );
    for (path, other) in [
        ("/detection/repository", json!("other/repo")),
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
            published_round(&ctx, "ctx", &workflow, &changed, &payload, &parents).is_err(),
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
            published_round(&ctx, "ctx", &workflow, &report, &changed, &parents).is_err(),
            "{path}"
        );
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
