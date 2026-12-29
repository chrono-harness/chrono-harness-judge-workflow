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
        for negotiated in [false, true] {
            let link = chrono_bulk::Exchange::new(
                "evaluate-workflow-v1",
                input.as_bytes(),
                80,
                80,
                65536,
                65536,
            )
            .unwrap();
            let mut env = std::collections::BTreeMap::new();
            if negotiated {
                link.configure(&mut env);
            }
            let mut child = Command::new(env!("CARGO_BIN_EXE_workflow-under-test"))
                .arg("evaluate-workflow-v1")
                .env_clear()
                .envs(env)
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
                .write_all(if negotiated {
                    link.input(input.as_bytes())
                } else {
                    input.as_bytes()
                })
                .unwrap();
            let out = child.wait_with_output().unwrap();
            assert!(
                out.status.success() && out.stderr.is_empty(),
                "{case}: {out:?}"
            );
            let bytes = if negotiated {
                assert_eq!(out.stdout.len(), 80);
                link.finish(out.stdout).unwrap()
            } else {
                out.stdout
            };
            let decision: Value = serde_json::from_slice(&bytes).unwrap();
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
    }
    fs::remove_file(root.join("chrono-harness")).unwrap();
    fs::remove_file(root.join("context")).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[cfg(not(verus_keep_ghost))]
mod delivery {
    use serde_json::{Value, json};
    use sha2::{Digest, Sha256};
    use std::{
        fs,
        io::Write,
        os::unix::fs::symlink,
        path::{Path, PathBuf},
        process::{Command, Stdio},
    };

    const CERT: &str = ".chrono-harness/state/certificate";
    const REPORT: &str = ".chrono-harness/state/report";
    fn hash(bytes: &[u8]) -> String {
        hex::encode(Sha256::digest(bytes))
    }
    // These fixture identities contain only ASCII keys and integer JSON numbers.
    fn digest(v: &Value) -> String {
        hash(&serde_json::to_vec(v).unwrap())
    }

    struct Host {
        root: PathBuf,
        previous: Value,
        workflow: Value,
    }
    impl Host {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir().join(format!("workflow-{name}-{}", std::process::id()));
            fs::create_dir(&path).unwrap();
            let root = path.canonicalize().unwrap();
            let image = |id: &str, path: &str| {
                let file = Path::new(path).canonicalize().unwrap();
                json!({"id":id,"executable":file,"sha256":hash(&fs::read(&file).unwrap())})
            };
            let previous = image("previous", env!("CARGO_BIN_EXE_workflow-runner"));
            let workflow = image("workflow", env!("CARGO_BIN_EXE_workflow-under-test"));
            symlink(
                previous["executable"].as_str().unwrap(),
                root.join("chrono-harness"),
            )
            .unwrap();
            Self {
                root,
                previous,
                workflow,
            }
        }

        fn record(&self, judge: &Value, outputs: Value, id: &str) -> Value {
            json!({"id":judge["id"],"state":"executed","request_id":id,"binding":judge,
                "request_digest":"stdin","exit_code":0,
                "response":{"judge_id":judge["id"],"request_id":id,"status":"pass","outputs":outputs,"findings":[]},
                "process":{"argv":[judge["executable"]],"cwd":self.root,"environment":{"KEY":"value"},
                "stdin_sha256":"stdin","stdout_sha256":"stdout","stderr_sha256":"stderr","stdout_bytes":[],
                "executable":judge["executable"],"sha256":judge["sha256"]}})
        }

        fn fixture(&self, id: &str, collection: bool, certificate: Option<&Value>) -> Value {
            let root = &self.root;
            let mut ctx = json!({"schema_version":2,"base":"old","dev_tip":"old","fork_point":"old","candidate":id,
                "branch_ref":"integration/check","run_kind":"integration","branch_started_at":"2026-01-01T00:00:00Z",
                "observed_at":"2026-01-01T00:01:00Z"});
            if let Some(sha) = certificate {
                ctx["integration_evidence"] = sha.clone();
                ctx["run_kind"] = json!("delivery");
                ctx["branch_ref"] = json!("feature/ship");
                ctx["observed_at"] = json!("2026-01-01T00:02:00Z");
            }
            let context = root.join(id);
            fs::write(&context, ctx.to_string()).unwrap();
            let mut effective = json!({"schema":"chrono-effective-inputs/v2",
                "endpoints":{"base":{"commit":"old","files":{"external":{"location":"/external/data"}}},
                    "candidate":{"commit":id,"files":{"absolute":{"location":root.join("in")}, "relative":{"location":"src/lib.rs"}}}}});
            effective["identity"] = json!(digest(&effective["endpoints"]));
            let mut plan = json!({"schema":"plan","identity":id,"root":root,"binding":{"candidate":id,
                "base":"old","registry":"registry","context":digest(&ctx)},"environment":{"KEY":"value"},
                "selected":{"test:a":["verify"],"test:b":["verify"]},"operations":[],"tools":{}});
            let mut tests = json!({"plan":id,"selected":["test:a","test:b"],"tests":{"test:a":"passed","test:b":"passed"},
                "executed":[],"removed":{},"blocked":[]});
            plan["operations"] = json!([{"method":{"operation":"verify","tool":"compiler","argv":[root]},
                "predecessors":[],"timeout_seconds":20,"output_limit_bytes":4096}]);
            if collection {
                tests["scope"] = json!("collect");
                tests["completion"] = json!({"schema":"chrono-collected-completion/v1","status":"passed",
                    "global_selected":["test:a","test:b"],"tools":{"compiler":"collected"},
                    "required_units":["left","right"],"reports":[{"unit":"right"},{"unit":"left"}]});
            } else {
                let tool = root.join("bin/compiler");
                plan["tools"]["compiler"] = json!({"program":"compiler","path":tool,"sha256":"tool",
                    "version":{"argv":[tool,"--version"],"executable":tool,"sha256":"tool","cwd":root,
                        "environment":{"KEY":"value"},"stdin_sha256":"empty","stdout_sha256":"version",
                        "stderr_sha256":"empty","stdout_bytes":[]}});
                let mut process = plan["tools"]["compiler"]["version"].clone();
                process["argv"] = json!([tool, root]);
                process["stdout_sha256"] = json!("result");
                tests["executed"] = json!([{"operation":"verify","status":"passed",
                    "receipt":{"process":process,"owner":"direct"}}]);
            }
            let outputs = json!({"impact":{"schema":"chrono-filemap-impact/v6","delta":[],"required_tests":[{"node":"test:a"},{"node":"test:b"}],
                "workflow":{"schema":"chrono-workflow-selection/v1","integration_required":true}},
                "tests":tests,"execution_plan":plan,"effective_inputs":effective,"costs":{"declared_before":{}}});
            let previous = self.record(&self.previous, outputs, "prev");
            let mut request = json!({"base":{"commit":"old","tree":"bt","root":root},
                "candidate":{"commit":id,"tree":"ct","root":root},"registries":{"digest":"registry"},
                "context":{"path":context,"sha256":digest(&ctx)},"request_id":id,"judge_id":"workflow",
                "runner":{"path":root.join("chrono-harness"),"sha256":self.previous["sha256"]},"config_path":"config",
                "delta":[],"impact":{},"prior_results":[previous["response"]],
                "observations":{"environment":{"effective":{"KEY":"value"}},"judges":[previous],"report_path":REPORT}});
            if collection {
                request["scope"] = json!({"kind":"collect","manifest":"units"});
            }
            let config = json!({"schema_version":1,"registries":{"filemap":"filemap","projects":"projects","workflow":"workflow","judges":"judges"},
                "tools":[{"id":"chrono-judge-registration","program":"registration"},{"id":"chrono-judge-routes","program":"routes"},
                    {"id":"chrono-judge-projects","program":"projects"}],
                "protocol":{"timeout_seconds":10,"stdout_limit_bytes":65536},"execution_units":{"collection_limits":{"report_bytes":65536}}});
            let workflow = json!({"schema_version":1,"target_branch":"dev","integration_prefix":"integration/","feature_prefix":"feature/",
                "staleness":{"max_age_hours":1,"max_behind_commits":2},"integration":{"evidence":CERT,"bind":["base","candidate_tree","registry_digest",
                    "executables","tools","environment","effective_inputs","required_tests","results_digest"]}});
            let view = json!({"commits":["old",id],"request_id":id,"git_facts":{"binding":"pair","processes":["registered"]},
                "config":config,"projects":{"schema_version":1},"filemap":{"schema_version":1},
                "judges":{"schema_version":1,"judges":[self.previous,self.workflow]},"workflow":workflow,
                "methods":{"Ok":{"verify":[{"operation":"verify","tool":"compiler","argv":["{root}"]}]}},
                "test_operations":{"test:a":["verify"],"test:b":["verify"]},"effective_inputs":{"Ok":effective},
                "changes":{"requests":{"Ok":{}},"removed_tests":{},"removed_owners":[],"ambiguities":{}},"conversion":{}});
            json!({"request":request,"view":view})
        }

        fn run(&self, case: &str, fixture: &Value, expected: Option<&str>) -> (Value, Vec<String>) {
            let root = &self.root;
            fs::write(root.join("fixture"), fixture.to_string()).unwrap();
            fs::write(root.join("queries"), "").unwrap();
            let mut child = Command::new(env!("CARGO_BIN_EXE_workflow-under-test"))
                .arg("evaluate-workflow-v1")
                .env_clear()
                .env("PATH", root)
                .env("CASE", case)
                .env("DELIVERY", "1")
                .current_dir(root)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            let prepared = json!({"admission":{"Ok":null},"request":fixture["request"]});
            child
                .stdin
                .take()
                .unwrap()
                .write_all(prepared.to_string().as_bytes())
                .unwrap();
            let out = child.wait_with_output().unwrap();
            assert!(
                out.status.success() && out.stderr.is_empty(),
                "{case}: {out:?}"
            );
            let response: Value = serde_json::from_slice(&out.stdout).unwrap();
            let messages = &response["findings"];
            let queries = fs::read_to_string(root.join("queries")).unwrap();
            let outputs = &response["outputs"];
            if let Some(message) = expected {
                assert_eq!(
                    messages[0]["message"], message,
                    "{case}: {response} {queries}"
                );
                assert_ne!(response["status"], "pass");
                assert!(outputs.get("workflow").is_none());
            } else {
                assert_eq!(response["status"], "pass", "{case}: {response} {queries}");
                assert_eq!(messages, &json!([]));
                if fixture["request"]["scope"]["kind"] == "unit" {
                    assert!(
                        outputs["workflow"]
                            .get("input_completeness_proven")
                            .is_none()
                    );
                } else {
                    assert_eq!(outputs["workflow"]["input_completeness_proven"], false);
                }
            }
            (outputs.clone(), queries.lines().map(String::from).collect())
        }
    }

    #[test]
    fn branch_lag_is_measured_for_both_roles_and_limited_for_features() {
        let host = Host::new("lag");
        for (branch, target, expected) in [
            ("integration/next", "integration", None),
            (
                "feature/next",
                "delivery",
                Some("E_BRANCH_STALE: behind=4; age_ns=60000000000"),
            ),
        ] {
            let mut fixture = host.fixture("current", false, None);
            let context = host.root.join("current");
            let mut ctx: Value = serde_json::from_slice(&fs::read(&context).unwrap()).unwrap();
            ctx["branch_ref"] = json!(branch);
            ctx["run_kind"] = json!(target);
            ctx["fork_point"] = json!("fork");
            fs::write(context, ctx.to_string()).unwrap();
            fixture["request"]["context"]["sha256"] = json!(digest(&ctx));
            replace_outputs(&mut fixture, |out| {
                out["execution_plan"]["binding"]["context"] = json!(digest(&ctx))
            });
            let (outputs, calls) = host.run("branch-lag", &fixture, expected);
            assert_eq!(calls[1], "old:fork");
            if expected.is_none() {
                assert_eq!(outputs["workflow"]["mode"], "integration_run");
                assert_eq!(outputs["workflow"]["branch"]["behind_commits"], 4);
                assert_eq!(outputs["workflow"]["branch"]["age_seconds"], 60.0);
            }
        }
        fs::remove_dir_all(&host.root).unwrap();
    }

    #[test]
    fn collected_certificate_replays_originals_before_accepting_delivery() {
        let host = Host::new("collected");
        let producer = host.fixture("producer", true, None);
        let (outputs, calls) = host.run("produce", &producer, None);
        let online = [
            "workflow-views-v1",
            "read-results-v1",
            "check-plan-receipts-v1",
            "check-collection-v1",
            "plan-context-v1",
        ];
        assert_eq!(calls, online);
        assert_eq!(outputs["workflow"]["mode"], "integration_run");
        let bytes = fs::read(host.root.join(CERT)).unwrap();
        let claim = &outputs["workflow"]["integration"];
        assert_eq!(claim["path"], CERT);
        assert_eq!(claim["sha256"], hash(&bytes));
        assert_eq!(claim["producer_report"], REPORT);
        let request = &producer["request"];
        let own = host.record(&host.workflow, outputs.clone(), "producer");
        let report = json!({"status":"pass","report_path":REPORT,"base":"old","candidate":"producer","candidate_tree":"ct",
            "registry_digest":"registry","context_digest":request["context"]["sha256"],
            "request":request,"findings":[],"artifacts":{"unit":"original"},
            "judges":[request["observations"]["judges"][0],own],"executables":[request["runner"]]});
        fs::write(host.root.join(REPORT), report.to_string()).unwrap();
        let mut delivery = host.fixture("consumer", true, Some(&claim["sha256"]));
        delivery["producer"] = request.clone();
        let replay = [
            "read-results-v1",
            "check-plan-receipts-v1",
            "producer-context",
            "collection-plan-v1",
            "replay",
            "check-retained",
        ];
        let calls: Vec<_> = online.into_iter().chain(replay).collect();
        let (delivered, trace) = host.run("delivery", &delivery, None);
        assert_eq!(trace, calls);
        let mut expired = delivery.clone();
        let context = host.root.join("consumer");
        let original = fs::read(&context).unwrap();
        let mut late: Value = serde_json::from_slice(&original).unwrap();
        late["branch_started_at"] = json!("2026-01-01T01:01:00Z");
        late["observed_at"] = json!("2026-01-01T01:01:00.000000001Z");
        fs::write(&context, late.to_string()).unwrap();
        expired["request"]["context"]["sha256"] = json!(digest(&late));
        replace_outputs(&mut expired, |out| {
            out["execution_plan"]["binding"]["context"] = json!(digest(&late))
        });
        host.run(
            "expired",
            &expired,
            Some("E_INTEGRATION_MISMATCH: E_BRANCH_STALE: age_ns=3600000000001"),
        );
        fs::write(&context, original).unwrap();
        let verdict = &delivered["workflow"];
        assert_eq!(verdict["mode"], "delivery");
        assert_eq!(
            verdict["integration"],
            json!({"sha256":claim["sha256"],"producer_report":REPORT,
            "producer_report_sha256":hash(report.to_string().as_bytes()),"producer_candidate":"producer",
            "consumer_candidate":"consumer","candidate_tree":"ct","commit_metadata_mapped":true})
        );
        assert_eq!(
            delivered["git_facts"]["processes"],
            json!([0, "registered", 1, "replayed", 2])
        );
        for (case, cause, steps) in [
            (
                "oversize",
                "collected producer metadata and original streams exceed registered bound",
                2,
            ),
            (
                "extra-key",
                "E_WORKFLOW_EVIDENCE: route context query identity",
                3,
            ),
            ("plan", "collected global declaration plan differs", 4),
            ("reject-replay", "missing replayed registration view", 5),
            ("nonempty", "unexpected check-collection-v1 response", 6),
            ("refusal", "retained rejected", 6),
        ] {
            let (out, trace) = host.run(
                case,
                &delivery,
                Some(&format!("E_INTEGRATION_MISMATCH: {cause}")),
            );
            assert_eq!(trace, calls[..online.len() + steps], "{case}");
            if steps >= 5 {
                assert_eq!(out["git_facts"], delivered["git_facts"]);
            }
        }
        // The digest in the delivery verdict names the retained bytes, while
        // the binding checks operate on the expanded reply.
        let mut scoped = delivery.clone();
        scoped["metadata"] =
            json!({"report_encoding":"chrono-scoped-report/v1","candidate":"producer"});
        scoped["expanded"] = report.clone();
        let metadata = scoped["metadata"].to_string();
        fs::write(host.root.join(REPORT), &metadata).unwrap();
        let prefix = online.len() + 2;
        let mut expected = calls.clone();
        expected.splice(prefix..prefix, ["transport", "expand"]);
        let (actual, log) = host.run("scoped", &scoped, None);
        assert_eq!(log, expected);
        let mut wanted = delivered.clone();
        wanted["workflow"]["integration"]["producer_report_sha256"] =
            json!(hash(metadata.as_bytes()));
        assert_eq!(actual, wanted);

        for (case, reason, expanded) in [
            (
                "oversize",
                "collected producer metadata and original streams exceed registered bound",
                false,
            ),
            ("expand-error", "missing original stream", true),
            (
                "wrong-tree",
                "producer runner did not finalize a matching successful report",
                true,
            ),
            (
                "unknown-encoding",
                "unsupported producer report encoding",
                false,
            ),
        ] {
            let mut bad = scoped.clone();
            if case == "wrong-tree" {
                bad["expanded"]["candidate_tree"] = json!("foreign");
            }
            if case == "unknown-encoding" {
                bad["metadata"]["report_encoding"] = Value::Null;
            }
            fs::write(host.root.join(REPORT), bad["metadata"].to_string()).unwrap();
            let (_, log) = host.run(
                case,
                &bad,
                Some(&format!("E_INTEGRATION_MISMATCH: {reason}")),
            );
            assert_eq!(
                log,
                expected[..prefix + 1 + usize::from(expanded)],
                "{case}"
            );
        }
        fs::write(host.root.join(CERT), b"substituted").unwrap();
        let (_, trace) = host.run(
            "substitution",
            &delivery,
            Some("E_INTEGRATION_MISMATCH: certificate byte digest differs"),
        );
        assert_eq!(trace, online);
        fs::remove_dir_all(&host.root).unwrap();
    }

    fn replace_outputs(fixture: &mut Value, update: impl FnOnce(&mut Value)) {
        let prior = &mut fixture["request"]["prior_results"][0];
        update(&mut prior["outputs"]);
        fixture["request"]["observations"]["judges"][0]["response"] = prior.clone();
    }

    #[test]
    fn unit_contribution_uses_the_first_global_selection_and_never_certifies() {
        let host = Host::new("unit");
        let mut unit = host.fixture("unit", false, None);
        unit["request"]["scope"] = json!({"kind":"unit","unit":"left"});
        unit["request"]["observations"]["execution_units"] =
            json!({"units":{"left":["test:a"],"right":["test:b"]}});
        // A unit returns before global transitions or certificate validation.
        unit["view"]["changes"] = Value::Null;
        replace_outputs(&mut unit, |out| {
            out["global_selected"] = json!(["test:b", "test:a"]);
            out["impact"]["tests"] = json!(["test:a"]);
            out["execution_plan"]["selected"] = json!({"test:a":["verify"]});
            out["tests"]["scope"] = json!("unit:left");
            out["tests"]["selected"] = json!(["test:a"]);
            out["tests"]["tests"] = json!({"test:a":"passed"});
        });
        let queries = [
            "workflow-views-v1",
            "read-results-v1",
            "check-plan-receipts-v1",
            "plan-context-v1",
            "required-units",
        ];
        let (outputs, trace) = host.run("unit", &unit, None);
        assert_eq!(trace, queries);
        let v = &outputs["workflow"];
        assert_eq!(v["mode"], "contribution");
        assert_eq!(v["unit"], "left");
        assert_eq!(v["completion"], "pending collection");
        assert_eq!(v["integration_required"], true);
        assert_eq!(v["integration"], Value::Null);
        assert_eq!(v["global_selected"], json!(["test:b", "test:a"]));
        assert_eq!(v["selected"], json!({"test:a":["verify"]}));
        assert_eq!(v["required_units"], json!(["left", "right"]));
        assert_eq!(v["binding"]["required_tests"]["selected"], v["selected"]);
        assert!(v.get("transitions").is_none());
        let (_, trace) = host.run(
            "unit-error",
            &unit,
            Some("E_WORKFLOW_INPUT: execution units: missing registered test"),
        );
        assert_eq!(trace, queries);
        let mut bad = unit.clone();
        replace_outputs(&mut bad, |out| out["tests"]["scope"] = json!("unit:right"));
        let (_, trace) = host.run(
            "scope",
            &bad,
            Some("E_WORKFLOW_EVIDENCE: contribution identity"),
        );
        assert_eq!(trace, queries[..2]);
        replace_outputs(&mut unit, |out| {
            out.as_object_mut().unwrap().remove("global_selected");
        });
        let (out, trace) = host.run("fallback", &unit, None);
        assert_eq!(trace, queries);
        assert_eq!(out["workflow"]["global_selected"], json!(["test:a"]));
        assert_eq!(out["workflow"]["required_units"], json!(["left"]));
        assert!(!host.root.join(CERT).exists());
        fs::remove_dir_all(&host.root).unwrap();
    }

    #[test]
    fn target_push_uses_the_fixed_originals_and_ordinary_delivery_skips_the_certificate() {
        let host = Host::new("modes");
        let mut push = host.fixture("after", false, None);
        let ctx = json!({"schema_version":2,"operation":"validate.delta","run_kind":"push",
            "base":"old","dev_tip":"old","candidate":"after","retained_inputs":"registered.json",
            "fork_point":"old","branch_ref":"feature/check","branch_started_at":"2026-01-01T00:00:00Z",
            "observed_at":"2026-01-01T00:01:00Z"});
        fs::write(host.root.join("after"), ctx.to_string()).unwrap();
        let identity = digest(&ctx);
        push["request"]["context"]["sha256"] = json!(identity);
        replace_outputs(&mut push, |out| {
            out["execution_plan"]["binding"]["context"] = json!(identity)
        });
        push["report"] = json!({"schema":"chrono-ci-inputs/v1","source":"push-before-after","event":"push",
            "initial":false,"base":"old","candidate":"after","event_head":"after",
            "full_context":{"semantic_digest":identity},
            "detection":{"schema":"chrono-ci-detection/v2","repository":"host/books",
                "event":"push","source":"push-before-after","initial":false,"base":"old",
                "candidate":"after","event_head":"after"}});
        push["payload"] = json!({"repository":{"full_name":"host/books"},"ref":"refs/heads/dev",
            "before":"old","after":"after","created":false,"deleted":false});
        push["report_ref"] = json!({"path":"report","sha256":digest(&push["report"])});
        push["payload_ref"] = json!({"path":"payload","sha256":digest(&push["payload"])});
        push["request"]["observations"]["preparation"] = json!({"result":{"source":"ci","evidence":{
            "event":"push","source":"push-before-after","report_path":"report",
            "report_sha256":push["report_ref"]["sha256"],"payload":push["payload_ref"]}}});
        let (result, trace) = host.run("push", &push, None);
        let order = [
            "workflow-views-v1",
            "report",
            "payload",
            "read-results-v1",
            "check-plan-receipts-v1",
            "plan-context-v1",
        ];
        assert_eq!(trace, order);
        let verdict = &result["workflow"];
        assert_eq!(verdict["mode"], "push_delta");
        assert_eq!(
            verdict["branch"],
            json!({"kind":"push","source":"push-before-after","branch_ref":"dev"})
        );
        assert_eq!(verdict["integration_required"], true);
        assert_eq!(verdict["integration"], Value::Null);
        assert_eq!(
            verdict["transitions"],
            json!({"retirements":[],"ambiguities":[],"migrations":[],"history_executed":false})
        );
        push["payload"]["before"] = json!("another");
        push["payload_ref"]["sha256"] = json!(digest(&push["payload"]));
        push["request"]["observations"]["preparation"]["result"]["evidence"]["payload"] =
            push["payload_ref"].clone();
        let (_, trace) = host.run(
            "range",
            &push,
            Some("E_BRANCH_CONTEXT: native push differs from its fixed range or context"),
        );
        assert_eq!(trace, order[..3]);
        push["request"]["observations"]["preparation"] = Value::Null;
        let (_, trace) = host.run(
            "no-preparation",
            &push,
            Some("E_BRANCH_CONTEXT: invalid explicit run kind"),
        );
        assert_eq!(trace, order[..1]);

        let mut ordinary = host.fixture("ordinary", false, Some(&Value::Null));
        // 2026-01-01 00:03 UTC, one minute after the original observation.
        let current = json!({"context_digest":ordinary["request"]["context"]["sha256"],
            "unix_timestamp_nanos":"1767225780000000000"});
        ordinary["request"]["observations"]["preparation"] =
            json!({"result":{"evidence":{"current_observation":current}}});
        replace_outputs(&mut ordinary, |out| {
            out["impact"]["workflow"]["integration_required"] = json!(false)
        });
        let (out, trace) = host.run("ordinary", &ordinary, None);
        assert_eq!(
            trace,
            [
                "workflow-views-v1",
                "read-results-v1",
                "check-plan-receipts-v1",
                "plan-context-v1"
            ]
        );
        let v = &out["workflow"];
        assert_eq!(v["branch"]["kind"], "feature");
        assert_eq!(v["mode"], "ordinary_delta");
        assert_eq!(v["branch"]["current_observation"], current);
        assert_eq!(v["branch"]["age_seconds"], 180.0);
        let mut earlier = ordinary.clone();
        earlier["request"]["observations"]["preparation"]["result"]["evidence"]["current_observation"]
            ["unix_timestamp_nanos"] = json!("1767225719999999999");
        let (_, early) = host.run(
            "backwards",
            &earlier,
            Some("E_BRANCH_CONTEXT: current observation precedes original production"),
        );
        assert_eq!(early, order[..1]);
        assert_eq!(v["integration_required"], false);
        assert_eq!(v["integration"], Value::Null);
        assert_eq!(v["transitions"], verdict["transitions"]);
        replace_outputs(&mut ordinary, |out| {
            out["impact"]["workflow"]["integration_required"] = json!(true)
        });
        host.run(
            "required",
            &ordinary,
            Some("E_INTEGRATION_REQUIRED: no evidence digest"),
        );
        assert!(!host.root.join(CERT).exists());
        fs::remove_dir_all(&host.root).unwrap();
    }

    #[test]
    fn pull_preparation_reads_both_originals_and_binds_the_ordered_parents() {
        let host = Host::new("pull");
        let mut pull = host.fixture("merge", false, None);
        let publication = json!({"repository":"host/books","target_repository":"host/books","source_ref":"feature/book",
            "target_ref":"dev","first_remote_commit":"first","published_at":"2026-01-01T00:00:00Z","target_commit":"old",
            "target_activity":1,"publication_activity":2,"head_publication":{"activity":3,"head":"head","published_at":"2026-01-01T01:59:53Z"}});
        let ctx = json!({"schema_version":2,"base":"old","dev_tip":"old","candidate":"merge","fork_point":"old",
            "branch_ref":"feature/book","branch_started_at":publication["published_at"],"observed_at":"2026-01-01T02:00:00Z",
            "run_kind":"integration","github_branch_publication":publication});
        let origin = json!({"branch_ref":ctx["branch_ref"],"fork_point":"old","source_head":"first",
            "source_context_sha256":digest(&publication),"run_kind":"integration","publication":publication,
            "branch_started_at":ctx["branch_started_at"]});
        let run = json!({"repository":"host/books","run_id":42,"run_attempt":2});
        let mut report = json!({"schema":"chrono-ci-inputs/v1","source":"pr-workflow-merge-tree","event":"pull_request",
            "initial":false,"base":"old","candidate":"merge","event_head":"head",
            "full_context":{"semantic_digest":digest(&ctx)},"native_run":run});
        let mut detection = report.clone();
        detection["schema"] = json!("chrono-ci-detection/v2");
        detection
            .as_object_mut()
            .unwrap()
            .extend(run.as_object().unwrap().clone());
        detection["worktree_observation"] =
            json!({"origin":origin,"observed_at":ctx["observed_at"]});
        report["detection"] = detection;
        let payload = json!({"repository":{"full_name":"host/books"},"pull_request":{"number":4,
            "base":{"ref":"dev","repo":{"full_name":"host/books"}},
            "head":{"ref":"feature/book","repo":{"full_name":"host/books"},"sha":"head"}}});
        pull["report_ref"] = json!({"path":"report","sha256":digest(&report)});
        pull["payload_ref"] = json!({"path":"payload","sha256":digest(&payload)});
        pull["request"]["observations"]["preparation"] = json!({"result":{"source":"ci","evidence":{
            "event":"pull_request","source":"pr-workflow-merge-tree","report_path":"report",
            "report_sha256":digest(&report),"payload":pull["payload_ref"]}}});
        pull["report"] = report;
        pull["payload"] = payload;
        pull["parents"] = json!(["old", "head"]);
        fs::write(host.root.join("merge"), ctx.to_string()).unwrap();
        pull["request"]["context"]["sha256"] = json!(digest(&ctx));
        replace_outputs(&mut pull, |out| {
            out["execution_plan"]["binding"]["context"] = json!(digest(&ctx))
        });
        let (out, trace) = host.run("pr", &pull, None);
        let order = [
            "workflow-views-v1",
            "report",
            "payload",
            "parents",
            "old:old",
            "old:merge",
            "old:merge",
            "read-results-v1",
            "check-plan-receipts-v1",
            "plan-context-v1",
        ];
        assert_eq!(trace, order);
        let v = &out["workflow"];
        assert_eq!(v["mode"], "integration_run");
        assert_eq!(v["branch"]["kind"], "integration");
        assert_eq!(v["branch"]["source"], "github-branch-publication");
        assert_eq!(v["branch"]["branch_ref"], "feature/book");
        assert_eq!(v["branch"]["age_seconds"], 7.0);
        assert_eq!(v["branch"]["branch_started_at"], ctx["branch_started_at"]);
        assert_eq!(
            v["branch"]["head_publication"],
            publication["head_publication"]
        );
        let certificate = fs::read(host.root.join(CERT)).unwrap();
        assert_eq!(v["integration"]["sha256"], hash(&certificate));
        for (case, message, count) in [
            ("missing-report", "missing report", 2),
            ("missing-payload", "missing payload", 3),
            ("parent-error", "parent lookup failed", 4),
        ] {
            let (_, trace) = host.run(case, &pull, Some(message));
            assert_eq!(trace, order[..count]);
        }
        for parents in [
            json!(["old"]),
            json!(["other", "head"]),
            json!(["old", "other"]),
            json!(["head", "old"]),
        ] {
            pull["parents"] = parents;
            let (_, trace) = host.run(
                "wrong-parents",
                &pull,
                Some("E_BRANCH_CONTEXT: published branch differs from the bound native run"),
            );
            assert_eq!(trace, order[..4]);
        }
        pull["request"]["observations"]["preparation"] = Value::Null;
        let (_, trace) = host.run(
            "no-ci",
            &pull,
            Some("E_BRANCH_CONTEXT: published branch requires native CI preparation"),
        );
        assert_eq!(trace, order[..1]);
        assert_eq!(fs::read(host.root.join(CERT)).unwrap(), certificate);
        fs::remove_dir_all(&host.root).unwrap();
    }

    #[test]
    fn endpoint_migrations_deduplicate_sort_and_stop_at_the_first_failed_pair() {
        let host = Host::new("migration");
        let mut f = host.fixture("migration", false, None);
        f["versions"] = json!({"base":{"config":5,"filemap":1,"projects":1,"workflow":1},
            "candidate":{"config":2,"filemap":3,"projects":2,"workflow":2}});
        let a = json!({"from_version":1,"to_version":2,"id":"first"});
        let b = json!({"from_version":1,"to_version":3,"id":"second"});
        let c = json!({"from_version":5,"to_version":2,"id":"downgrade"});
        f["view"]["conversion"] = Value::Null;
        f["view"]["workflow"]["migrations"] = json!([c,b,{"from_version":1,"to_version":4},a]);
        let (result, log) = host.run("migrate", &f, None);
        let order = [
            "base",
            "candidate",
            "workflow-views-v1",
            "read-results-v1",
            "check-plan-receipts-v1",
            "plan-context-v1",
            "base",
            "candidate",
        ];
        assert_eq!(log, order);
        assert_eq!(
            result["workflow"]["transitions"]["migrations"],
            json!([a, b, c])
        );
        let missing = "E_MIGRATION_EVIDENCE: missing/ambiguous schema migration";
        let mut scripted = a.clone();
        scripted["script"] = json!("convert");
        scripted["test"] = json!("a");
        scripted["mappings"] = json!({"a":"b"});
        for (declarations, error) in [
            (json!([c, b]), missing),
            (json!([b, c, a, a]), missing),
            (
                json!([c, scripted]),
                "E_MIGRATION_EVIDENCE: declared data conversion requires its retained execution and passing test",
            ),
        ] {
            f["view"]["workflow"]["migrations"] = declarations;
            let (_, trace) = host.run("invalid", &f, Some(error));
            assert_eq!(trace, order);
        }
        f["versions"] = json!({"base":{"workflow":1},"candidate":{"workflow":2}});
        f["view"]["workflow"]["migrations"] = json!([scripted]);
        let input = json!({"profile":{"script":"convert","test":"a"}});
        let output = json!({"mappings":{"a":"b"}});
        let mut process=f["request"]["prior_results"][0]["outputs"]["tests"]["executed"][0]["receipt"]["process"].clone();
        process["argv"] = json!(["convert"]);
        process["stdin_sha256"] = json!(digest(&input));
        process["stdout_sha256"] = json!(digest(&output));
        process["stdout_bytes"] = json!(serde_json::to_vec(&output).unwrap());
        f["view"]["conversion"] = json!({"input":input,"input_digest":digest(&input),"output":output,
            "output_digest":digest(&output),"process":process});
        let (result, trace) = host.run("script", &f, None);
        assert_eq!(trace[..order.len()], order);
        assert_eq!(trace[order.len()..], ["conversion"]);
        assert_eq!(
            result["workflow"]["transitions"]["migrations"],
            json!([scripted])
        );
        f["view"]["conversion"]["input_digest"] = json!("changed");
        let (_, bad) = host.run(
            "changed",
            &f,
            Some("E_MIGRATION_EVIDENCE: conversion differs from declaration"),
        );
        assert_eq!(bad, trace);
        fs::remove_dir_all(&host.root).unwrap();
    }

    #[test]
    fn public_history_uses_the_fork_and_unpublished_current_clock() {
        // Isolate the public history reader's PATH from all other tests.
        if std::env::var_os("WORKFLOW_HISTORY_CHILD").is_none() {
            let host = Host::new("public");
            let fixture = host.fixture("tip", false, None);
            fs::write(host.root.join("fixture"), fixture.to_string()).unwrap();
            fs::write(host.root.join("queries"), "").unwrap();
            let output = Command::new(std::env::current_exe().unwrap())
                .args([
                    "--exact",
                    "delivery::public_history_uses_the_fork_and_unpublished_current_clock",
                ])
                .env_clear()
                .env("WORKFLOW_HISTORY_CHILD", "1")
                .env("DELIVERY", "1")
                .env("CASE", "history")
                .env("PATH", &host.root)
                .current_dir(&host.root)
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
            assert_eq!(
                fs::read_to_string(host.root.join("queries")).unwrap(),
                "history\nfork:old\nfork:tip\nold:fork\n"
            );
            fs::remove_dir_all(&host.root).unwrap();
            return;
        }
        let ctx = json!({"base":"old","dev_tip":"old","fork_point":"fork","branch_ref":"feature/sample",
            "branch_started_at":"2026-01-01T00:00:00Z","observed_at":"2026-01-01T00:01:00Z"});
        let policy = json!({"feature_prefix":"feature/","integration_prefix":"integration/","target_branch":"dev",
            "staleness":{"max_age_hours":1,"max_behind_commits":2}});
        let state =
            chrono_judge_workflow::branch(&std::env::current_dir().unwrap(), "tip", &ctx, &policy)
                .unwrap();
        assert_eq!(state["kind"], "feature");
        assert_eq!(state["behind_commits"], 0);
        let now = |n: &str| {
            chrono_judge_workflow::current_observation_age(
                &ctx,
                &policy,
                &json!({"unix_timestamp_nanos":n}),
            )
        };
        assert_eq!(now("1767229200000000000").unwrap().whole_seconds(), 3600);
        assert_eq!(
            now("1767225659999999999").unwrap_err(),
            "E_BRANCH_CONTEXT: current observation precedes original production"
        );
    }

    #[test]
    fn cli_routes_usage_and_preserves_delegated_bytes_and_status() {
        use std::{ffi::OsString, os::unix::ffi::OsStringExt};
        let host = Host::new("entry");
        let cli = fs::canonicalize(std::env::var_os("CHRONO_WORKFLOW_TEST_CLI").unwrap()).unwrap();
        let command = || {
            let mut command = Command::new(&cli);
            command
                .env_clear()
                .current_dir(&host.root)
                .env("PATH", &host.root);
            command
        };
        for (all, messages, chinese) in [("C", "zh_CN", false), ("", "zh_CN.UTF-8", true)] {
            let out = command()
                .env("LC_ALL", all)
                .env("LC_MESSAGES", messages)
                .args(["check-observation-age", "extra"])
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(2));
            assert!(out.stdout.is_empty());
            let err = String::from_utf8(out.stderr).unwrap();
            assert!(err.starts_with("E_USAGE: check-observation-age "));
            assert_eq!(err.contains("reads JSON from stdin"), !chinese);
        }
        let version = command().arg("--version").output().unwrap();
        assert!(version.status.success());
        let line = String::from_utf8(version.stdout).unwrap();
        let mut child = command()
            .env("EXPECTED_CLI", &cli)
            .env(
                "EXPECTED_VERSION",
                line.trim().strip_prefix("chrono-judge-workflow ").unwrap(),
            )
            .arg("--opaque")
            .arg(OsString::from_vec(b"arg\xff".to_vec()))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(b"request").unwrap();
        let out = child.wait_with_output().unwrap();
        assert_eq!(out.status.code(), Some(7), "{out:?}");
        assert_eq!(out.stdout, b"response");
        assert_eq!(out.stderr, b"delegated diagnostic\n");
        fs::remove_dir_all(&host.root).unwrap();
    }

    #[test]
    fn integration_binds_tool_and_endpoint_locations_and_preserves_first_failure() {
        let host = Host::new("tool");
        let fixture = host.fixture("direct", false, None);
        let mut invalid = fixture.clone();
        invalid["request"]["observations"]["report_path"] = json!("unretained");
        host.run(
            "missing",
            &invalid,
            Some("E_WORKFLOW_EVIDENCE: retained runner report path missing"),
        );
        assert!(!host.root.join(CERT).exists());
        let path = host.root.join(CERT);
        fs::create_dir_all(&path).unwrap();
        let reason = std::io::Error::from_raw_os_error(libc::EISDIR).to_string();
        host.run("write-error", &fixture, Some(&reason));
        fs::remove_dir(path).unwrap();
        fs::write(host.root.join("processes"), "").unwrap();
        let (out, trace) = host.run("direct", &fixture, None);
        assert_eq!(
            trace,
            [
                "workflow-views-v1",
                "read-results-v1",
                "check-plan-receipts-v1",
                "plan-context-v1"
            ]
        );
        assert_eq!(out["workflow"]["mode"], "integration_run");
        assert_eq!(
            fs::read_to_string(host.root.join("processes")).unwrap(),
            "receipt\ntool\n"
        );
        let bytes = fs::read(host.root.join(CERT)).unwrap();
        let cert: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            cert["tools"]["compiler"],
            json!({"program":"compiler","path":"host:bin/compiler","sha256":"tool",
            "version_argv":["--version"],"version_stdout_sha256":"version","version_stderr_sha256":"empty"})
        );
        assert_eq!(
            cert["effective_inputs"],
            json!({"base":{"commit":"old","files":{"external":{"location":"external:/external/data"}}},
            "candidate":{"tree":"ct","files":{"absolute":{"location":"host:in"},"relative":{"location":"host:src/lib.rs"}}}})
        );
        for (case, error) in [
            ("tool", "E_WORKFLOW_EVIDENCE: tool observation mismatch"),
            ("location", "E_WORKFLOW_INPUT: location"),
            ("files", "E_WORKFLOW_INPUT: files"),
        ] {
            let mut bad = fixture.clone();
            let effective = &mut bad["view"]["effective_inputs"]["Ok"];
            effective["endpoints"]["base"]["files"]["external"]["location"] = Value::Null;
            if case == "files" {
                effective["endpoints"]["base"]["files"] = Value::Null;
            }
            effective["identity"] = json!(digest(&effective["endpoints"]));
            let inputs = effective.clone();
            let prior = &mut bad["request"]["prior_results"][0];
            prior["outputs"]["effective_inputs"] = inputs;
            if case == "tool" {
                prior["outputs"]["execution_plan"]["tools"]["compiler"]["version"]["argv"][0] =
                    json!("other");
            }
            bad["request"]["observations"]["judges"][0]["response"] = prior.clone();
            host.run(case, &bad, Some(error));
            assert_eq!(fs::read(host.root.join(CERT)).unwrap(), bytes);
        }
        fs::remove_dir_all(&host.root).unwrap();
    }
}
