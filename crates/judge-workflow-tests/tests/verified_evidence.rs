//! Independent boundary expectations for workflow evidence admission.
#![allow(unexpected_cfgs)]

#[path = "../../judge-workflow/src/verified_evidence.rs"]
mod policy;

#[cfg(not(verus_keep_ghost))]
use vstd::prelude::verus;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::vpanic as panic;

#[cfg(verus_keep_ghost)]
#[path = "installed_judge.rs"]
mod installed;

#[cfg(verus_keep_ghost)]
#[path = "fixtures/workflow_runner.rs"]
mod workflow_runner;

#[cfg(verus_keep_ghost)]
use policy::evidence::{InputIdentity, input_identity};

#[cfg(not(verus_keep_ghost))]
#[test]
fn method_rows_keep_plan_order_and_stop_at_the_first_invalid_entry() {
    use std::cell::RefCell;
    let run = |methods: &[Option<u8>]| {
        let log = RefCell::new(Vec::new());
        let result = policy::method_contracts(
            methods.len(),
            |i| {
                log.borrow_mut().push((i, "read"));
                methods[i]
            },
            |i, d| {
                log.borrow_mut().push((i, "admit"));
                *d != 0
            },
            |i, d| {
                log.borrow_mut().push((i, "bind"));
                (i, d)
            },
        );
        (result, log.into_inner())
    };
    assert_eq!(run(&[]), (Ok(vec![]), vec![]));
    assert_eq!(
        run(&[Some(5), Some(3), Some(5)]).0,
        Ok(vec![(0, 5), (1, 3), (2, 5)])
    );
    assert_eq!(
        run(&[None, Some(0)]),
        (
            Err((0, "E_WORKFLOW_EVIDENCE: method declaration")),
            vec![(0, "read")]
        )
    );
    assert_eq!(
        run(&[Some(8), Some(0), None]),
        (
            Err((1, "E_WORKFLOW_EVIDENCE: changed method")),
            vec![
                (0, "read"),
                (0, "admit"),
                (0, "bind"),
                (1, "read"),
                (1, "admit")
            ]
        )
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn reply_decoding_and_pipe_closure_preserve_errors_and_stop_early() {
    use policy::{close_in_order, close_opened, decode_reply};
    let partial = decode_reply::<u8, _, _, _>(
        b"0",
        false,
        |_| panic!("decoded an incomplete reply"),
        || "incomplete",
    );
    assert_eq!(partial, Err("incomplete"));
    for decoded in [Ok(7), Err("bad data")] {
        let out = decode_reply(
            b"0\n",
            true,
            |bytes| {
                assert_eq!(bytes, b"0\n");
                decoded
            },
            || panic!("discarded complete reply"),
        );
        assert_eq!(out, decoded);
    }
    for missing in [None, Some(Err("open"))] {
        assert_eq!(
            close_opened(missing, |_: u8| panic!("no connection")),
            Ok(())
        );
    }
    let first = close_opened(Some(Ok(17)), |id| {
        assert_eq!(id, 17);
        Err("evidence")
    });
    assert_eq!(
        close_in_order(first, || panic!("took the second connection")),
        Err("evidence")
    );
    assert_eq!(
        close_in_order(Ok(()), || Err("artifacts")),
        Err("artifacts")
    );
    assert_eq!(close_in_order::<&str, _>(Ok(()), || Ok(())), Ok(()));
}

verus! {
#[cfg(verus_keep_ghost)]
fn unique_declarations_and_matching_judges() {
    use policy::evidence::{complete_predecessors, declaration, executable_matches};
    expect(complete_predecessors(2, 2, 2));
    expect(!complete_predecessors(2, 2, 1));
    expect(!complete_predecessors(2, 1, 1));
    expect(!complete_predecessors(1, 2, 1));
    expect(!executable_matches(false, true));
    expect(!executable_matches(true, false));
    expect(executable_matches(true, true));
    let one = [42u8];
    let two = [42u8, 42u8];
    expect(declaration::<u8>(None).is_none());
    expect(declaration(Some(&two)).is_none());
    expect(declaration(Some(&one)) == Some(&42u8));
}

#[cfg(verus_keep_ghost)]
fn input_schema_and_both_endpoints_are_required() {
    use policy::evidence::{execution_record, execution_scope, valid_inputs, location_kind};
    let schema = Some("chrono-effective-inputs/v2");
    expect(valid_inputs(schema, true, true, true));
    expect(valid_inputs(Some("chrono-effective-inputs/v1"), true, true, true));
    expect(!valid_inputs(None, true, true, true));
    expect(!valid_inputs(Some("unknown"), true, true, true));
    expect(!valid_inputs(schema, false, true, true));
    expect(!valid_inputs(schema, true, false, true));
    expect(!valid_inputs(schema, true, true, false));
    expect(!execution_scope(true, false));
    expect(execution_scope(false, false));
    expect(execution_scope(true, true));
    expect(execution_record(Some(4), false).is_none());
    expect(execution_record(None, true).is_none());
    expect(execution_record(Some(4), true) == Some(4));
    let local = location_kind(true);
    let outside = location_kind(false);
    assert(local@ == "host"@ && outside@ == "external"@);
}

#[cfg(verus_keep_ghost)]
fn registration_error_precedes_missing_replay() {
    use policy::registration::{ViewResult, view_result};
    let failed = view_result(Some(12u8), true, None);
    let missing = view_result(None::<u8>, true, Some(false));
    let confirmed = view_result(None::<u8>, true, Some(true));
    let direct = view_result(None::<u8>, false, None);
    assert(failed == ViewResult::Reported(12u8));
    assert(missing == ViewResult::<u8>::MissingReplay);
    assert(confirmed == ViewResult::<u8>::Accepted);
    assert(direct == ViewResult::<u8>::Accepted);
}

#[cfg(verus_keep_ghost)]
fn unresolved_programs_and_failed_queries() {
    use policy::query::{Program, Transport, select_program, transport};
    use policy::installed::{executable_entry, resolved_path};
    let registered = select_program(Some(1u8), Some(2u8));
    let bound = select_program(None, Some(2u8));
    let fallback = select_program::<u8>(None, None);
    assert(registered == Program::Tool(1u8));
    assert(bound == Program::Judge(2u8));
    assert(fallback == Program::<u8>::Default);
    let failed = transport(false, Err(3u8));
    let write = transport(true, Err(3u8));
    let ok = transport::<u8>(true, Ok(()));
    assert(failed == Transport::<u8>::Runner);
    assert(write == Transport::Write(3u8));
    assert(ok == Transport::<u8>::Reply);
    expect(!executable_entry(false, Some(0)));
    expect(!executable_entry(true, None));
    expect(!executable_entry(true, Some(-1)));
    expect(executable_entry(true, Some(0)));
    expect(!resolved_path(None));
    expect(!resolved_path(Some(false)));
    expect(resolved_path(Some(true)));
}

fn expect(condition: bool) requires condition {
    if !condition { panic!(); }
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn impact_and_route_plan_must_match_the_actual_request() {
    let impact = Some("chrono-filemap-impact/v6");
    let selection = Some("chrono-workflow-selection/v1");
    expect(policy::admit_impact(impact, true, selection));
    expect(!policy::admit_impact(None, true, selection));
    expect(!policy::admit_impact(impact, false, selection));
    expect(!policy::admit_impact(impact, true, None));
    expect(policy::admit_plan_binding(true, true));
    expect(!policy::admit_plan_binding(false, true));
    expect(!policy::admit_plan_binding(true, false));
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn declared_tool_and_expanded_arguments_must_both_match() {
    proof {
        reveal_strlit("bash");
        reveal_strlit("cargo");
        assert("bash"@[0] != "cargo"@[0]);
    }
    expect(policy::admit_method("bash", "bash", true));
    expect(!policy::admit_method("cargo", "bash", true));
    expect(!policy::admit_method("bash", "bash", false));
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn git_fact_binding_rejects_bad_inputs_in_order() {
    use policy::{GitFactBindingError, registration_processes};
    let missing_local = registration_processes(None, None::<u8>, false);
    let missing_registration = registration_processes(Some(9), None::<u8>, false);
    let mismatch = registration_processes(Some(9), Some(42u8), false);
    let matching = registration_processes(Some(9), Some(42u8), true);
    expect(matches!(missing_local, Err(GitFactBindingError::LocalProcesses)));
    expect(matches!(missing_registration, Err(GitFactBindingError::RegistrationProcesses)));
    expect(matches!(mismatch, Err(GitFactBindingError::DifferentBinding)));
    expect(matches!(matching, Ok((9, 42))));
}

#[cfg(verus_keep_ghost)]
fn replay_needs_confirmation_and_keeps_local_process_boundaries() {
    expect(policy::registration::admit_replay(false, None));
    expect(policy::registration::admit_replay(true, Some(true)));
    expect(!policy::registration::admit_replay(true, None));
    expect(!policy::registration::admit_replay(true, Some(false)));
    expect(policy::splice_position(0, 0));
    expect(policy::splice_position(3, 3));
    expect(!policy::splice_position(4, 3));
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn registration_batches_are_taken_last_first_at_the_original_limit() {
    let mut pending = vec![(1usize, 10u8), (1usize, 11u8), (2usize, 12u8)];
    let last = policy::next_splice(&mut pending, 2);
    let second = policy::next_splice(&mut pending, 2);
    let first = policy::next_splice(&mut pending, 2);
    let exhausted = policy::next_splice(&mut pending, 2);
    expect(last == Ok(Some((2usize, 12u8))));
    expect(second == Ok(Some((1usize, 11u8))));
    expect(first == Ok(Some((1usize, 10u8))));
    expect(exhausted == Ok(None));
    let mut shrunk = vec![(3usize, 20u8), (2usize, 21u8)];
    let accepted = policy::next_splice(&mut shrunk, 2);
    let rejected = policy::next_splice(&mut shrunk, 2);
    expect(accepted == Ok(Some((2usize, 21u8))));
    expect(rejected.is_err());
}

#[cfg(verus_keep_ghost)]
fn effective_input_markers_select_only_their_own_digest() {
    let mode = input_identity(false,false);
    assert(matches!(mode,Some(InputIdentity::Endpoints)));
    let mode = input_identity(false,true);
    assert(matches!(mode,Some(InputIdentity::Endpoints)));
    let mode = input_identity(true,true);
    assert(matches!(mode,Some(InputIdentity::SchemaAndEndpoints)));
    let mode = input_identity(true,false);
    assert(matches!(mode,None));
}




#[cfg(verus_keep_ghost)]
fn query_keeps_both_raw_streams_and_requires_the_complete_declared_payload() {
    let data = [65u8, 0, 10, 255];
    let result = policy::query::split_payload(&data, 2, 2, 2);
    assert(result.is_some());
    let (out, err) = result.unwrap();
    assert(out@ == seq![65u8, 0u8] && err@ == seq![10u8, 255u8]);
    let success = policy::query::selected_stream(0, out, err);
    let failure = policy::query::selected_stream(7, out, err);
    let signal = policy::query::selected_stream(-1, out, err);
    assert(success == policy::query::CommandReply::Success(out));
    assert(failure == policy::query::CommandReply::Rejected(err));
    assert(signal == policy::query::CommandReply::Rejected(err));
    let truncated = policy::query::split_payload(&data, 2, 1, 4);
    let over = policy::query::split_payload(&data, 3, 1, 2);
    let overflow = policy::query::split_payload(&data, usize::MAX, 1, usize::MAX);
    assert(truncated.is_none() && over.is_none() && overflow.is_none());
    let first_newline = policy::query::header_end(&data);
    assert(first_newline == Some(2usize));
    let incomplete = policy::query::header_end(&[255u8, 0]);
    assert(incomplete.is_none());
}

#[cfg(verus_keep_ghost)]
fn empty_collection_acknowledgement_and_complete_session_line_are_distinct() {
    let passed = policy::session::successful_exit(true, Some(0i32));
    let failed = policy::session::successful_exit(false, Some(2i32));
    let signal = policy::session::successful_exit(false, None::<i32>);
    if passed.is_err() || failed != Err(Some(2i32)) || signal != Err(None) { panic!(); }
    let empty = policy::projects::collection_acknowledged(&[]);
    let extra = policy::projects::collection_acknowledged(&[10u8]);
    let ok = policy::projects::collection_result(Ok(Vec::new()));
    let newline = policy::projects::collection_result(Ok(vec![10u8]));
    let failed = policy::projects::collection_result(Err("query failed".to_string()));
    assert(ok.is_ok() && newline.is_err());
    assert(failed matches Err(e) && e@ == "query failed"@);
    let complete = policy::session::complete_reply(&[0u8, 10]);
    let partial = policy::session::complete_reply(&[10u8, 0]);
    let eof = policy::session::complete_reply(&[]);
    assert(empty && !extra && complete && !partial && !eof);
}

#[cfg(verus_keep_ghost)]
fn route_and_registration_bind_their_own_request_and_frame() {
    let route = policy::routes::context_matches("a", "a", true);
    let changed = policy::routes::context_matches("a", "a", false);
    let other = policy::routes::context_matches("a", "b", true);
    let ordinary = policy::registration::reply_matches("a", Some("a"), true);
    let missing = policy::registration::reply_matches("a", None, true);
    let wrong_commits = policy::registration::reply_matches("a", Some("a"), false);
    proof { reveal_strlit("a"); reveal_strlit("b"); assert("a"@[0] != "b"@[0]); }
    assert(route && !changed && !other && ordinary && !missing && !wrong_commits);
    let base = policy::facts::endpoint_name(policy::facts::Endpoint::Base);
    let candidate = policy::facts::endpoint_name(policy::facts::Endpoint::Candidate);
    assert(base@ == "base"@ && candidate@ == "candidate"@);
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn every_required_fact_admits_the_record() {
    let admitted = policy::admit_record(true, true, true, true, true, true, true);
    assert(admitted);
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn each_missing_fact_rejects_the_record() {
    let state = policy::admit_record(false, true, true, true, true, true, true);
    let judge = policy::admit_record(true, false, true, true, true, true, true);
    let request = policy::admit_record(true, true, false, true, true, true, true);
    let digest = policy::admit_record(true, true, true, false, true, true, true);
    let exit = policy::admit_record(true, true, true, true, false, true, true);
    let status = policy::admit_record(true, true, true, true, true, false, true);
    let response = policy::admit_record(true, true, true, true, true, true, false);
    assert(!state && !judge && !request && !digest && !exit && !status && !response);
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn all_false_and_single_boundary_facts_remain_rejected() {
    let all_false = policy::admit_record(false, false, false, false, false, false, false);
    let first_only = policy::admit_record(true, false, false, false, false, false, false);
    let state_missing = policy::admit_record(false, true, true, true, true, true, true);
    assert(!all_false && !first_only && !state_missing);
}


}

#[cfg(not(verus_keep_ghost))]
#[test]
fn mock_runner_output_preserves_error_precedence_and_the_original_command_streams() {
    use chrono_judge_workflow::decode_query_result;
    use std::{
        os::unix::process::ExitStatusExt,
        process::{ExitStatus, Output},
    };

    let reply = |host_exit, written: Result<(), String>, bytes: &[u8], host_err: &[u8]| {
        decode_query_result(
            "chrono-judge-projects",
            "read-results-v1",
            4,
            written,
            Output {
                status: ExitStatus::from_raw(host_exit << 8),
                stdout: bytes.to_vec(),
                stderr: host_err.to_vec(),
            },
        )
    };
    assert_eq!(
        reply(2, Err("write failed".into()), b"", b"timed out\n"),
        Err("timed out".into())
    );
    assert_eq!(
        reply(0, Err("write failed".into()), b"", b""),
        Err("write failed".into())
    );
    assert_eq!(
        reply(0, Ok(()), b"{}", b""),
        Err("missing command result header".into())
    );
    let frame = |code, stdout: usize, stderr: usize, bytes: &[u8]| {
        let mut row = format!(
            "{{\"exit_code\":{code},\"stdout_length\":{stdout},\"stderr_length\":{stderr}}}\n"
        )
        .into_bytes();
        row.extend_from_slice(bytes);
        row
    };
    assert_eq!(
        reply(0, Ok(()), &frame(0, 3, 2, &[0, 10, 255, 254, 0]), b""),
        Ok(vec![0, 10, 255])
    );
    assert_eq!(
        reply(0, Ok(()), &frame(9, 1, 4, b"xerr\n"), b""),
        Err("err".into())
    );
    assert_eq!(
        reply(0, Ok(()), &frame(9, 1, 0, b"x"), b""),
        Err("chrono-judge-projects read-results-v1 exited with 9".into())
    );
    assert!(
        reply(0, Ok(()), &frame(9, 0, 1, &[255]), b"")
            .unwrap_err()
            .contains("utf-8")
    );
    for (stdout, stderr, bytes) in [
        (2, 1, &b"ab"[..]),
        (0, 0, &b"x"[..]),
        (5, 0, &b"12345"[..]),
        (0, 5, &b"12345"[..]),
    ] {
        assert_eq!(
            reply(0, Ok(()), &frame(0, stdout, stderr, bytes), b""),
            Err("invalid command result lengths".into())
        );
    }
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn registration_batches_preserve_equal_offsets_and_use_the_original_limit() {
    let mut rows = vec![1, 2, 3];
    let mut pending = Vec::new();
    for (at, batch) in [(0, vec![0]), (1, vec![4, 5]), (1, vec![6]), (3, vec![7])] {
        policy::store_processes(&mut pending, Some(Some(at)), Some(Some(batch)), true).unwrap();
    }
    assert_eq!(
        policy::store_processes(&mut pending, Some(None), None, false),
        Err("E_GIT_FACTS: unbound registration reader")
    );
    assert_eq!(
        policy::store_processes(&mut pending, Some(None), Some(None), false),
        Err("E_GIT_FACTS: invalid workflow processes")
    );
    policy::merge_history(&mut rows, pending).unwrap();
    assert_eq!(rows, [0, 1, 4, 5, 6, 2, 3, 7]);
    let mut shrunk = vec![1];
    assert_eq!(
        policy::merge_history(&mut shrunk, vec![(2, vec![3]), (1, vec![2])]),
        Err("E_GIT_FACTS: workflow process history shrank")
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn workflow_entry_checks_registration_identity_before_facts_and_preserves_bound_failures() {
    use serde_json::{Value, json};
    use sha2::{Digest, Sha256};
    use std::{
        fs,
        io::Write,
        os::unix::fs::symlink,
        process::{Command, Stdio},
    };
    let dir = std::env::temp_dir().join(format!("workflow-views-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let root = dir.canonicalize().unwrap();
    let runner = env!("CARGO_BIN_EXE_workflow-runner");
    symlink(runner, root.join("chrono-harness")).unwrap();
    let sha = hex::encode(Sha256::digest(fs::read(runner).unwrap()));
    fs::write(root.join("context"), br#"{"schema_version":1}"#).unwrap();
    let input = json!({"admission":{"Ok":null},"request":{
        "base":{"commit":"old","tree":"bt","root":root},
        "candidate":{"commit":"new","tree":"ct","root":root},
        "request_id":"w","judge_id":"workflow","registries":{"digest":"registry"},
        "runner":{"path":"chrono-harness","sha256":sha},"config_path":"config",
        "context":{"path":root.join("context"),"sha256":"stale"},
        "observations":{"environment":{"effective":{"KEY":"value"}}},
        "delta":[],"impact":{},"prior_results":[]
    }})
    .to_string();
    let merged = json!(["before", "registry-a", "registry-b", "after"]);
    let local = json!(["before", "after"]);
    for (case, reason, expected) in [
        (
            "foreign",
            "E_PROTOCOL: registration workflow query identity",
            json!(["unbound"]),
        ),
        (
            "local",
            "E_GIT_FACTS: invalid workflow processes",
            local.clone(),
        ),
        (
            "array",
            "E_GIT_FACTS: invalid registration processes",
            local.clone(),
        ),
        (
            "header",
            "E_GIT_FACTS: workflow and registration bindings differ",
            local,
        ),
        (
            "error",
            "invalid registration workflow error",
            merged.clone(),
        ),
        ("reported", "E_REGISTRY: rejected", merged.clone()),
        (
            "shrank",
            "E_GIT_FACTS: workflow process history shrank",
            Value::Null,
        ),
        (
            "accepted",
            "E_BRANCH_CONTEXT: workflow requires matching explicit v2 context",
            merged.clone(),
        ),
        (
            "close",
            "chrono-harness judge-evidence-v1: exit status: 5",
            merged,
        ),
    ] {
        let mut child = Command::new(env!("CARGO_BIN_EXE_workflow-under-test"))
            .arg("evaluate-workflow-v1")
            .env_clear()
            .env("PATH", &root)
            .env("CASE", case)
            .current_dir(&root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let out = child.wait_with_output().unwrap();
        assert!(
            out.status.success() && out.stderr.is_empty(),
            "{case}: {out:?}"
        );
        let decision: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(
            decision["findings"][0]["message"], reason,
            "{case}: {decision}"
        );
        assert_eq!(
            decision["outputs"]["git_facts"]["processes"], expected,
            "{case}"
        );
        assert!(decision["outputs"].get("workflow").is_none());
    }
    fs::remove_file(root.join("chrono-harness")).unwrap();
    fs::remove_file(root.join("context")).unwrap();
    fs::remove_dir(dir).unwrap();
}
