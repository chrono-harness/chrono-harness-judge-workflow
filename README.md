# chrono-harness-judge-workflow

[简体中文](README.zh-CN.md) · [Setup and checks](.chrono-harness/USAGE.md) · [Requirements](spec/catalog.json) · [Contributor guide](CLAUDE.md)

Workflow checks branch freshness, integration evidence and retirement conditions. It decides whether a candidate can proceed and verifies delivery against the actual inputs.

<a id="检查本地分支上下文的有效期"></a>
Workflow can receive the prepared evaluation and exchange the two registry snapshots, plans and receipts through verified files. Git fact sessions retain their ordered replies. Both directions select the file channel independently at 64 MiB or above a smaller pipe budget. The caller supplies a private directory in `CHRONO_BULK_V1`. Check the operation, length, file identity and SHA-256 before decoding. Only a successful process can return a file. Keep existing validation and never rerun a failed command to switch channels.

## Check a branch observation

After [setup](.chrono-harness/USAGE.md), run the standalone query from the repository root. It compares the supplied UTC times and needs no runner.

```sh
mise exec -- chrono-judge-workflow check-observation-age <<'JSON'
{"context":{"branch_started_at":"2026-01-01T00:00:00Z","observed_at":"2026-01-01T01:00:00Z"},"workflow":{"staleness":{"max_age_hours":1}}}
JSON
```

Exactly one hour is valid. Expect exit 0. Change the observation to `01:00:01Z` on the same day to exceed the limit and get exit 1. Invalid input or invocation exits 2. Inspect stderr for the reason.

## Recover a rejected candidate

- For `E_BRANCH_CONTEXT`, check the UTC fields, time order, threshold and original provenance. Keep the actual event and detection report.
- For `E_BRANCH_STALE` on a feature branch, preserve your changes, rebuild from current `dev` under this host’s policy and recheck. With limits of 3 commits and 24 hours, equality passes. Either 4 commits or 25 hours exceeds the limit. For an expired integration observation, run a fresh check.
- For `E_INTEGRATION_REQUIRED`, supply the required integration result. For `E_INTEGRATION_MISMATCH`, compare base, final tree, registry digest, tools, execution and test results with the actual candidate. Recheck affected inputs.

## How provenance changes the decision

A local checkout uses the registered work branch role. With CI setting `full_contexts.worktree_origin.source = "github-branch-publication"`, the host checks the GitHub PR merge commit. Workflow confirms the contributing repository, branch, target, run and both merge parents from the original event and detection report. The output keeps the actual branch and sets `branch.source = "github-branch-publication"`. Both sources require freshness and integration tests.

With a [CI detector](https://github.com/chrono-harness/chrono-harness-ci/issues/388) supporting `github-fixed-head-publication`, a same-repository PR can use the recorded head push time when both original target and fork point equal the checked baseline. Workflow verifies the activity, commit and chronology, retaining `branch_started_at` and `head_publication`. A 44-hour feature branch with a valid push 7 seconds ago has an effective age of 7 seconds. Exceeding the limit still fails. Without that push record, age starts at branch creation.

For a target other than `target_branch`, the exact name must have a nonempty suffix after `integration_prefix`. Register exact names in the native v2 CI provider's `collection.pull_request_branches` for PRs and `collection.push_branches` for pushes. To include all valid names under `integration/`, set that prefix in the workflow and list `integration/**` in both arrays. For example, `integration/release/next` qualifies. A push-only pattern does not establish this target role. Both the detector and the preparation report must identify the same provider bytes at the fixed candidate. A PR from a feature branch still requires the original publication and merge evidence. Only global collection completes a unit-based integration run.

For `run_kind=integration`, a local or verified same-repository source under the registered `integration/` prefix may outlive the feature limits. It must differ from `target_branch` and match no feature prefix. Workflow still measures age and lag and checks ancestry. Feature PRs and forks retain both limits. When reusing results, `max_age_hours` limits elapsed time since the original `observed_at`. For `check-observation-age`, provide `context.branch_ref`, `context.run_kind`, the workflow’s two prefixes and `target_branch`. To evaluate reuse, supply `current_observation.unix_timestamp_nanos` as a decimal string alongside `context` and `workflow`. Without that clock the command checks the original observation only.

For a native target push, Workflow checks the actual before/after range. It validates repository, target, detection report and digest-bound context against the event, then checks this run’s execution, test, cost and transition evidence. The global verdict is `push_delta`. Units contribute results. Missing or inconsistent native evidence invalidates the push context.

## Required tools and evidence

| Provider | Responsibility |
| --- | --- |
| Projects | Install a release supporting `read-results-v1` and `check-collection-v1` for full workflow. Select the program by tool ID `chrono-judge-projects`, reuse the default judge’s registered path and digest, or use the registered execution PATH when neither exists. Normal results and historical credentials use digests of normalized Projects output. |
| Routes | Pin one release for `check-plan-receipts-v1`, `plan-context-v1` and `collection-plan-v1` during integration and delivery review. Routes interprets ordering, receipt matches and argument expansion. Workflow checks delivery context, test completion, collection obligations and original reports. |
| Registration | The pinned `workflow-views-v1` reads original registrations at both host commits and interprets registrations, inputs and retirements. Workflow combines them with actual results, prior costs and original reports. |
| Runner | Production and test manifests and locks use only local and third-party Rust packages. Full mode finds the installed `chrono-harness` on the launch PATH, checks its SHA-256 against the request, then uses that path for fixed Git facts, sealed requests, original process receipts and protection during delivery review. Both commits, registered tools and hashes, certificate result digests and original judge processes remain part of the decision. |

Upgrade with a Runner providing `git-facts-v1` operation `reachable-difference-count`. It counts commits reachable only from `include`, excluding `exclude`, following all merge parents. Zero establishes ancestry in the tested direction. Local worktrees count lag from the original fork. Verified GitHub PRs count baseline commits missing from the candidate. Both must establish a common fork ancestor, sufficient shallow history and acceptable age.

Delivery certificates use Registration’s effective input identity. Without an identity field, check the endpoint digest. For `chrono-effective-input-identity/v2`, check the combined identity, schema and endpoint digest. Unknown identities fail.

## Verify changes

Run `mise exec -- ./check.sh` from the root. The mise configuration pins Verus. Git changes select branch, execution and certificate checks and their consumers.

## Maintain the specification

Update behavior, acceptance and prerequisites in the implementation PR. [The English catalog](spec/catalog.json) supplies criterion bindings. Keep [the Chinese translation](spec/catalog.zh-CN.json) aligned by ID and acceptance order. From the [entry repository](https://github.com/chrono-harness/chrono-harness-main), run `mise exec -- chrono-spec list judge-workflow` to browse its indexed revision. See the [SPEC protocol](https://github.com/chrono-harness/chrono-harness-main/blob/dev/spec/graph.md).
