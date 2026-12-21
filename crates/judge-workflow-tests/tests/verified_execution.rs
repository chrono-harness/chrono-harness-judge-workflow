#[cfg(verus_keep_ghost)]
#[path = "proof_support/judge-workflow/full_short.rs"]
mod freshness;

#[path = "../../judge-workflow/src/verified_execution.rs"]
mod policy;

#[cfg(not(verus_keep_ghost))]
use chrono_judge_workflow::RunKind;
use vstd::prelude::*;

#[cfg(verus_keep_ghost)]
use vstd::string::StringSliceAdditionalSpecFns;

#[cfg(verus_keep_ghost)]
use vstd::vpanic as panic;

#[cfg(not(verus_keep_ghost))]
#[test]
fn operation_receipts_preserve_error_priority_and_stop_at_the_first_failure() {
    use std::cell::RefCell;
    let log = RefCell::new(Vec::new());
    let visit = |count: usize, invalid: usize, record, route_error: bool| {
        log.borrow_mut().clear();
        let result = policy::check_operations(count, |i| {
            log.borrow_mut().push((i, "lookup"));
            policy::check_receipt(
                if i == invalid {
                    record
                } else {
                    Some((true, Some(i)))
                },
                || {
                    log.borrow_mut().push((i, "route"));
                    (i == invalid && route_error).then(|| format!("route {i}"))
                },
                |receipt| {
                    log.borrow_mut().push((receipt, "process"));
                    if receipt == invalid {
                        Err(format!("process {receipt}"))
                    } else {
                        Ok(())
                    }
                },
            )
            .err()
        });
        (result, log.take())
    };
    assert_eq!(visit(0, 0, None, true), (Ok(()), vec![]));
    let first = [(0, "lookup"), (0, "route"), (0, "process")];
    assert_eq!(visit(1, 1, None, false), (Ok(()), first.to_vec()));
    for (record, route_error, error, stages) in [
        (
            None,
            true,
            "E_WORKFLOW_EVIDENCE: duplicate/missing operation",
            1,
        ),
        (
            Some((false, None)),
            true,
            "E_WORKFLOW_EVIDENCE: failed operation",
            1,
        ),
        (Some((true, None)), true, "route 1", 2),
        (
            Some((true, None)),
            false,
            "E_ROUTE_MISSING: missing execution receipt",
            2,
        ),
        (Some((true, Some(1))), false, "process 1", 3),
    ] {
        let (result, observed) = visit(3, 1, record, route_error);
        assert_eq!(result, Err((1, error.to_owned())));
        let mut expected = first.to_vec();
        expected.extend(
            [(1, "lookup"), (1, "route"), (1, "process")]
                .into_iter()
                .take(stages),
        );
        assert_eq!(observed, expected);
    }
}

#[cfg(not(verus_keep_ghost))]
fn version_command() -> std::process::Command {
    let cli = std::env::var_os("CHRONO_WORKFLOW_TEST_CLI")
        .expect("the native check supplies the built chrono-judge-workflow path");
    let mut command = std::process::Command::new(cli);
    command.arg("--version");
    command
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn version_writes_the_complete_line_to_stdout() {
    let manifest: toml::Table = include_str!("../../judge-workflow/Cargo.toml")
        .parse()
        .unwrap();
    let version = manifest["package"]["version"].as_str().unwrap();
    let output = version_command().output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        output.stdout,
        format!("chrono-judge-workflow {version}\n").as_bytes()
    );
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn version_reports_a_broken_stdout_pipe() {
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let output = version_command().stdout(writer).output().unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    let reason = std::io::Error::from_raw_os_error(libc::EPIPE);
    assert_eq!(
        output.stderr,
        format!("chrono-judge-workflow --version: write stdout: {reason}\n").as_bytes()
    );
}

#[cfg(not(verus_keep_ghost))]
#[test]
fn git_facts_survive_close_errors_and_failed_reads_stop_before_close() {
    use chrono_judge_workflow::finish_reader;
    for bound in [false, true] {
        for verdict in [Ok(7), Err("verdict")] {
            for read in [Ok(11), Err("facts")] {
                for close in [Ok(()), Err("close")] {
                    let mut collected = false;
                    let mut finished = false;
                    let result = finish_reader(
                        42,
                        bound,
                        verdict,
                        |reader| {
                            assert_eq!(*reader, 42);
                            collected = true;
                            read
                        },
                        |reader| {
                            assert_eq!(reader, 42);
                            finished = true;
                            close
                        },
                    );
                    assert_eq!(collected, bound);
                    if bound && read.is_err() {
                        assert!(!finished);
                        assert_eq!(result, (None, Err("facts")));
                    } else {
                        assert!(finished);
                        assert_eq!(result, (bound.then_some(11), close.and(verdict)));
                    }
                }
            }
        }
    }
}

verus! {
#[cfg(verus_keep_ghost)]
fn failed_finish_overrides_the_verdict_and_push_uses_no_new_clock() {
    use policy::workflow::{finish_result, refresh_clock, global_selection};
    let both = finish_result(Err(8u8), Err::<u8, u8>(5u8));
    let failed = finish_result(Ok(()), Err::<u8, u8>(5u8));
    let passed = finish_result(Ok::<(), u8>(()), Ok(7u8));
    assert(both == Err(8u8) && failed == Err(5u8) && passed == Ok(7u8));
    let push = refresh_clock(true, true);
    let absent = refresh_clock(false, false);
    let local = refresh_clock(false, true);
    assert(!push && !absent && local);
    let observed = global_selection(Some(&1u8), &2u8);
    let fallback = global_selection(None, &2u8);
    assert(*observed == 1 && *fallback == 2);
}

#[cfg(verus_keep_ghost)]
fn usage_language_examples() {
    proof {
        reveal_strlit("en");
        reveal_strlit("zh");
        reveal_strlit("fr");
        reveal_strlit("");
    }
    let first = policy::commands::usage_locale(Some("en"), Some("zh"), Some("fr"));
    let second = policy::commands::usage_locale(Some(""), Some("zh"), Some("en"));
    let last = policy::commands::usage_locale(None, Some(""), Some("fr"));
    let empty = policy::commands::usage_locale(None, None, None);
    assert(first@ == "en"@ && second@ == "zh"@ && last@ == "fr"@ && empty@ == ""@);
    let failed = policy::commands::output_result(Err(17u8));
    let passed = policy::commands::output_result::<u8>(Ok(()));
    assert(failed == (2u8, Some(17u8)) && passed == (0u8, None));
    let zh = policy::commands::chinese_usage("zh_CN");
    let tag = policy::commands::chinese_usage("zh-CN");
    let fallback = policy::commands::chinese_usage("");
    let other = policy::commands::chinese_usage("en_US");
    assert(zh && tag && !fallback && !other);
}


#[cfg(verus_keep_ghost)]
fn command_arity_and_run_kind_are_checked_at_the_public_entry() {
    use policy::commands::Command;
    #[cfg(verus_keep_ghost)]
    use policy::workflow::RunKind;
    let version = policy::commands::select_command(Some("--version"), 1);
    let version_with_args = policy::commands::select_command(Some("--version"), 2);
    let age = policy::commands::select_command(Some("check-observation-age"), 1);
    let extra = policy::commands::select_command(Some("check-observation-age"), 2);
    let evaluation = policy::commands::select_command(Some("evaluate-workflow-v1"), 1);
    let rest = policy::commands::select_command(None, 1);
    let delegated = policy::commands::select_command(Some("evaluate-workflow-v1"), 2);
    let integration = policy::workflow::run_kind(Some("integration"), true, false);
    let wrong_branch = policy::workflow::run_kind(Some("integration"), false, false);
    let delivery = policy::workflow::run_kind(Some("delivery"), false, false);
    let absent = policy::workflow::run_kind(None, true, false);
    let push = policy::workflow::run_kind(Some("push"), false, true);
    let claimed_push = policy::workflow::run_kind(Some("push"), false, false);
    proof {
        reveal_strlit("--version"); reveal_strlit("check-observation-age");
        reveal_strlit("evaluate-workflow-v1"); reveal_strlit("integration"); reveal_strlit("delivery");
        assert("--version"@[0] != "check-observation-age"@[0]);
        assert("--version"@[0] != "evaluate-workflow-v1"@[0]);
        assert("check-observation-age"@[0] != "evaluate-workflow-v1"@[0]);
        assert("integration"@[0] != "delivery"@[0]);
    }
    assert(version is Version && version_with_args is Delegate && age is Age && extra is Usage);
    assert(evaluation is Evaluate && rest is Delegate && delegated is Delegate);
    assert(integration is Some && integration.unwrap() is Integration && wrong_branch is None);
    assert(delivery is Some && delivery.unwrap() is Delivery && absent is None);
    assert(push is Some && push.unwrap() is Push && claimed_push is None);
}


#[cfg(verus_keep_ghost)]
fn freshness_failure_copy_follows_original_exit(exit_code: i32) {
    let retain = freshness::initial_check_needs_failure_copy(exit_code);
    if exit_code == 0 { assert(!retain); }
    if exit_code < 0 || exit_code > 0 { assert(retain); }
}

fn expect(actual: bool)
    requires actual,
    ensures actual,
{
    if !actual { panic!(); }
}

fn expect_code(actual: &str, expected: &str)
    requires actual.spec_bytes() == expected.spec_bytes(),
    ensures actual@ == expected@,
{
    proof {
        vstd::utf8::encode_utf8_decode_utf8(actual@);
        vstd::utf8::encode_utf8_decode_utf8(expected@);
    }
    let same = actual == expected;
    expect(same);
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn all_five_domain_rejections_have_fail_status() {
    proof {
        reveal_strlit("E_BRANCH_STALE: stale"); reveal_strlit("E_BRANCH_STALE");
        reveal_strlit("E_RETIREMENT");
        reveal_strlit("E_REQUIRED_TEST_REMOVED: test:a:b"); reveal_strlit("E_REQUIRED_TEST_REMOVED");
        reveal_strlit("E_INTEGRATION_REQUIRED:"); reveal_strlit("E_INTEGRATION_REQUIRED");
        reveal_strlit("E_INTEGRATION_MISMATCH: mismatch"); reveal_strlit("E_INTEGRATION_MISMATCH");
        broadcast use vstd::string::is_ascii_spec_bytes;
        assert(vstd::string::is_ascii("E_BRANCH_STALE: stale") && vstd::string::is_ascii("E_BRANCH_STALE"));
        assert(vstd::string::is_ascii("E_RETIREMENT"));
        assert(vstd::string::is_ascii("E_REQUIRED_TEST_REMOVED: test:a:b") && vstd::string::is_ascii("E_REQUIRED_TEST_REMOVED"));
        assert(vstd::string::is_ascii("E_INTEGRATION_REQUIRED:") && vstd::string::is_ascii("E_INTEGRATION_REQUIRED"));
        assert(vstd::string::is_ascii("E_INTEGRATION_MISMATCH: mismatch") && vstd::string::is_ascii("E_INTEGRATION_MISMATCH"));
        policy::response::code_ends_at("E_BRANCH_STALE: stale".spec_bytes(), 14);
        policy::response::code_ends_at("E_RETIREMENT".spec_bytes(), 12);
        policy::response::code_ends_at("E_REQUIRED_TEST_REMOVED: test:a:b".spec_bytes(), 23);
        policy::response::code_ends_at("E_INTEGRATION_REQUIRED:".spec_bytes(), 22);
        policy::response::code_ends_at("E_INTEGRATION_MISMATCH: mismatch".spec_bytes(), 22);
        assert("E_BRANCH_STALE: stale".spec_bytes().take(14) =~= "E_BRANCH_STALE".spec_bytes());
        assert("E_RETIREMENT".spec_bytes().take(12) =~= "E_RETIREMENT".spec_bytes());
        assert("E_REQUIRED_TEST_REMOVED: test:a:b".spec_bytes().take(23) =~= "E_REQUIRED_TEST_REMOVED".spec_bytes());
        assert("E_INTEGRATION_REQUIRED:".spec_bytes().take(22) =~= "E_INTEGRATION_REQUIRED".spec_bytes());
        assert("E_INTEGRATION_MISMATCH: mismatch".spec_bytes().take(22) =~= "E_INTEGRATION_MISMATCH".spec_bytes());
    }
    let (code, rejected) = policy::response::classify_error("E_BRANCH_STALE: stale", true, false);
    expect_code(code, "E_BRANCH_STALE");
    expect(rejected);
    let (code, rejected) = policy::response::classify_error("E_RETIREMENT", true, false);
    expect_code(code, "E_RETIREMENT");
    expect(rejected);
    let (code, rejected) = policy::response::classify_error("E_REQUIRED_TEST_REMOVED: test:a:b", true, false);
    expect_code(code, "E_REQUIRED_TEST_REMOVED");
    expect(rejected);
    let (code, rejected) = policy::response::classify_error("E_INTEGRATION_REQUIRED:", true, false);
    expect_code(code, "E_INTEGRATION_REQUIRED");
    expect(rejected);
    let (code, rejected) = policy::response::classify_error("E_INTEGRATION_MISMATCH: mismatch", true, false);
    expect_code(code, "E_INTEGRATION_MISMATCH");
    expect(rejected);
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn invalid_prefixes_preserve_the_workflow_fallback() {
    proof {
        reveal_strlit("E_BRANCH_STALE"); reveal_strlit("E_RETIREMENT");
        reveal_strlit("E_REQUIRED_TEST_REMOVED"); reveal_strlit("E_INTEGRATION_REQUIRED");
        reveal_strlit("E_INTEGRATION_MISMATCH");
        reveal_strlit(""); reveal_strlit(":E_BRANCH_STALE");
        reveal_strlit("e_BRANCH_STALE: lower"); reveal_strlit(" E_BRANCH_STALE: space");
        reveal_strlit("E: short"); reveal_strlit("E_WORKFLOW_INPUT");
        broadcast use vstd::string::is_ascii_spec_bytes;
        assert(vstd::string::is_ascii("") && vstd::string::is_ascii(":E_BRANCH_STALE"));
        assert(vstd::string::is_ascii("e_BRANCH_STALE: lower") && vstd::string::is_ascii(" E_BRANCH_STALE: space"));
        assert(vstd::string::is_ascii("E: short") && vstd::string::is_ascii("E_WORKFLOW_INPUT"));
        policy::response::code_ends_at("".spec_bytes(), 0);
        policy::response::code_ends_at(":E_BRANCH_STALE".spec_bytes(), 0);
        policy::response::code_ends_at("e_BRANCH_STALE: lower".spec_bytes(), 14);
        policy::response::code_ends_at(" E_BRANCH_STALE: space".spec_bytes(), 15);
        policy::response::code_ends_at("E: short".spec_bytes(), 1);
    }
    let (code, rejected) = policy::response::classify_error("", true, false);
    expect_code(code, "E_WORKFLOW_INPUT");
    expect(!rejected);
    let (code, rejected) = policy::response::classify_error(":E_BRANCH_STALE", true, false);
    expect_code(code, "E_WORKFLOW_INPUT");
    expect(!rejected);
    let (code, rejected) = policy::response::classify_error("e_BRANCH_STALE: lower", true, false);
    expect_code(code, "E_WORKFLOW_INPUT");
    expect(!rejected);
    let (code, rejected) = policy::response::classify_error(" E_BRANCH_STALE: space", true, false);
    expect_code(code, "E_WORKFLOW_INPUT");
    expect(!rejected);
    let (code, rejected) = policy::response::classify_error("E: short", true, false);
    expect_code(code, "E_WORKFLOW_INPUT");
    expect(!rejected);
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn complete_code_identity_is_required_for_a_rejection() {
    proof {
        reveal_strlit("E_BRANCH_STALE"); reveal_strlit("E_RETIREMENT");
        reveal_strlit("E_REQUIRED_TEST_REMOVED"); reveal_strlit("E_INTEGRATION_REQUIRED");
        reveal_strlit("E_INTEGRATION_MISMATCH");
        reveal_strlit("E_BRANCH_STALE_SUFFIX: detail"); reveal_strlit("E_BRANCH_STALE_SUFFIX");
        reveal_strlit("E_BRANCH_STALE\0: detail"); reveal_strlit("E_BRANCH_STALE\0");
        reveal_strlit("E_雪\0:后:文"); reveal_strlit("E_雪\0");
        reveal_strlit("E_:"); reveal_strlit("E_");
        broadcast use vstd::string::is_ascii_spec_bytes;
        assert(vstd::string::is_ascii("E_BRANCH_STALE_SUFFIX: detail") && vstd::string::is_ascii("E_BRANCH_STALE_SUFFIX"));
        assert(vstd::string::is_ascii("E_BRANCH_STALE\0: detail") && vstd::string::is_ascii("E_BRANCH_STALE\0"));
        assert(vstd::string::is_ascii("E_:") && vstd::string::is_ascii("E_"));
        policy::response::code_ends_at("E_BRANCH_STALE_SUFFIX: detail".spec_bytes(), 21);
        policy::response::code_ends_at("E_BRANCH_STALE\0: detail".spec_bytes(), 15);
        policy::response::code_ends_at("E_:".spec_bytes(), 2);
        assert('雪' as u32 == 38634 && '后' as u32 == 21518 && '文' as u32 == 25991);
        assert(vstd::utf8::encode_scalar(38634) == seq![233u8, 155, 170]) by (compute);
        assert(vstd::utf8::encode_scalar(21518) == seq![229u8, 144, 142]) by (compute);
        assert(vstd::utf8::encode_scalar(25991) == seq![230u8, 150, 135]) by (compute);
        assert(vstd::utf8::encode_scalar(69) == seq![69u8]) by (compute);
        assert(vstd::utf8::encode_scalar(95) == seq![95u8]) by (compute);
        assert(vstd::utf8::encode_scalar(0) == seq![0u8]) by (compute);
        assert(vstd::utf8::encode_scalar(58) == seq![58u8]) by (compute);
        reveal_with_fuel(vstd::utf8::encode_utf8, 9);
        assert("E_雪\0:后:文".spec_bytes() =~= seq![69u8, 95, 233, 155, 170, 0, 58, 229, 144, 142, 58, 230, 150, 135]);
        assert("E_雪\0".spec_bytes() =~= seq![69u8, 95, 233, 155, 170, 0]);
        policy::response::code_ends_at("E_雪\0:后:文".spec_bytes(), 6);
        assert("E_BRANCH_STALE_SUFFIX: detail".spec_bytes().take(21) =~= "E_BRANCH_STALE_SUFFIX".spec_bytes());
        assert("E_BRANCH_STALE\0: detail".spec_bytes().take(15) =~= "E_BRANCH_STALE\0".spec_bytes());
        assert("E_:".spec_bytes().take(2) =~= "E_".spec_bytes());
        assert("E_雪\0:后:文".spec_bytes().take(6) =~= "E_雪\0".spec_bytes());
    }
    let (code, rejected) = policy::response::classify_error("E_BRANCH_STALE_SUFFIX: detail", true, false);
    expect_code(code, "E_BRANCH_STALE_SUFFIX");
    expect(!rejected);
    let (code, rejected) = policy::response::classify_error("E_BRANCH_STALE\0: detail", true, false);
    expect_code(code, "E_BRANCH_STALE\0");
    expect(!rejected);
    let (code, rejected) = policy::response::classify_error("E_雪\0:后:文", true, false);
    expect_code(code, "E_雪\0");
    expect(!rejected);
    let (code, rejected) = policy::response::classify_error("E_:", true, false);
    expect_code(code, "E_");
    expect(!rejected);
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn collected_execution_requires_every_fact() {
    let admitted = policy::admit_collected(true, true, true, true, true, true, true, true, true);
    assert(admitted);
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn each_collected_execution_fact_is_required() {
    let schema = policy::admit_collected(false, true, true, true, true, true, true, true, true);
    let status = policy::admit_collected(true, false, true, true, true, true, true, true, true);
    let scope = policy::admit_collected(true, true, false, true, true, true, true, true, true);
    let selected = policy::admit_collected(true, true, true, false, true, true, true, true, true);
    let executed = policy::admit_collected(true, true, true, true, false, true, true, true, true);
    let blocked = policy::admit_collected(true, true, true, true, true, false, true, true, true);
    let plan = policy::admit_collected(true, true, true, true, true, true, false, true, true);
    let result_selected = policy::admit_collected(true, true, true, true, true, true, true, false, true);
    let tests = policy::admit_collected(true, true, true, true, true, true, true, true, false);
    assert(!schema && !status && !scope && !selected && !executed);
    assert(!blocked && !plan && !result_selected && !tests);
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn two_required_units_need_distinct_matching_reports() {
    expect(policy::admit_unit_coverage(2, 2, 2, true, 2));
    expect(policy::admit_unit_coverage(2, 2, 3, true, 2));
    expect(!policy::admit_unit_coverage(2, 1, 2, true, 1));
    expect(!policy::admit_unit_coverage(2, 2, 2, false, 2));
    expect(!policy::admit_unit_coverage(2, 2, 1, true, 1));
    expect(!policy::admit_unit_coverage(2, 2, 2, true, 1));
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn ordinary_execution_requires_every_fact() {
    let admitted = policy::admit_execution(true, true, true, true, true, true);
    let plan = policy::admit_execution(false, true, true, true, true, true);
    let scope = policy::admit_execution(true, false, true, true, true, true);
    let selected = policy::admit_execution(true, true, false, true, true, true);
    let tests = policy::admit_execution(true, true, true, false, true, true);
    let passed = policy::admit_execution(true, true, true, true, false, true);
    let count = policy::admit_execution(true, true, true, true, true, false);
    assert(admitted && !plan && !scope && !selected && !tests && !passed && !count);
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn all_false_execution_facts_are_rejected() {
    let collected = policy::admit_collected(false, false, false, false, false, false, false, false, false);
    let ordinary = policy::admit_execution(false, false, false, false, false, false);
    assert(!collected && !ordinary);
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn admission_preserves_the_request_or_the_runner_error() {
    expect(matches!(policy::admitted_request(43u8, Ok::<(), u8>(())), Ok(43)));
    expect(matches!(policy::admitted_request(43u8, Err(19u8)), Err(19)));
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn unit_contribution_takes_priority_over_either_global_path() {
    use policy::{GlobalMode, VerdictMode, verdict_mode};
    #[cfg(verus_keep_ghost)]
    use policy::workflow::RunKind;
    expect(matches!(verdict_mode(Some(1u8), RunKind::Integration, true), VerdictMode::Contribution(1)));
    expect(matches!(verdict_mode(Some(2u8), RunKind::Push, true), VerdictMode::Contribution(2)));
    expect(matches!(verdict_mode(None::<u8>, RunKind::Push, true), VerdictMode::Global(GlobalMode::Push)));
    expect(matches!(verdict_mode(None::<u8>, RunKind::Push, false), VerdictMode::Global(GlobalMode::Push)));
    expect(matches!(verdict_mode(None::<u8>, RunKind::Integration, true), VerdictMode::Global(GlobalMode::Integration)));
    expect(matches!(verdict_mode(None::<u8>, RunKind::Delivery, true), VerdictMode::Global(GlobalMode::Delivery)));
    expect(matches!(verdict_mode(None::<u8>, RunKind::Delivery, false), VerdictMode::Global(GlobalMode::Ordinary)));
}

#[cfg_attr(not(verus_keep_ghost), test)]
fn contribution_and_operation_receipts_keep_distinct_identities() {
    expect(policy::admit_contribution(true, false));
    expect(!policy::admit_contribution(false, false));
    expect(!policy::admit_contribution(true, true));
    expect(policy::admit_receipt_reply(true, 2, 2, true));
    expect(!policy::admit_receipt_reply(false, 2, 2, true));
    expect(!policy::admit_receipt_reply(true, 3, 2, true));
    expect(!policy::admit_receipt_reply(true, 2, 2, false));
    expect(policy::admit_operation(false, true));
    expect(!policy::admit_operation(true, true));
    expect(!policy::admit_operation(false, false));
}

}
