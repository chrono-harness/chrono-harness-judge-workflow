<a id="chrono-harness-judge-workflow-使用说明"></a>
# Develop chrono-harness-judge-workflow

[简体中文](USAGE.zh-CN.md) · [Product guide](../README.md) · [Requirements](../spec/catalog.json) · [Chrono Harness](https://github.com/chrono-harness/chrono-harness-main)

Check branch freshness, integration evidence and retirement conditions. Open routine PRs against `dev`. Stable versions ship from `main`.

## Install and restore tools

Run these commands from the repository root on first checkout.

```sh
mise trust
mise run harness-setup
```

Ordinary setup resolves the latest stable release of each selected Chrono command. The [installation request](installer/request.json) follows the [template answers](template-answers.yml). Keep both in sync when setting a per-tool `tool_versions` override. [mise](../.config/mise/conf.d/selected-chrono-harness.toml) reads versions and platform checksums from the resulting receipt.

Use `CHRONO_TOOL_CHANNEL=preview mise run harness-setup` to try a preview. You can also specify `stable` or an exact `v` tag. Rerun ordinary setup to restore the repository choices. [CI](ci/install.sh) uses fixed component actions and its registered recipe. Check the run for the versions used.

Run setup when starting a task and reread [CLAUDE.md](../CLAUDE.md) or its [AGENTS.md](../AGENTS.md) alias after a successful refresh. An unavailable rule source leaves the previous text intact and returns an error. Follow reminders returned during PR operations. Query GitHub with `mise exec -- chrono-pr pr-status --pr NUMBER --head-sha SHA` using the PR number and full head commit.

<a id="工作树自动维护"></a>
## Automatic worktree maintenance

In a primary checkout, `mise run harness-setup` installs the [pinned maintenance worker](maintenance-worker.toml). It checks [this host’s policy](cleanup.json) every two hours. After six continuous idle hours for a linked worktree, the worker checks for users and preserves source before cleanup. Protected directories and the original branch remain. For recovery, use the original commit, index and worktree references from the receipt as described in the [worktree recovery guide](https://github.com/chrono-harness/chrono-harness-worktree/blob/v0.1.36/README.md#到期工作树在哪一轮进入清理).

CI and linked worktrees skip installation. Use `CHRONO_WORKTREE_TIMER=off mise run harness-setup` to skip it for one invocation. To disable an existing service, run `mise exec -- chrono-worktree host-maintenance-uninstall --host-root . --label-prefix chrono.worktree` in the primary checkout.

<a id="本仓验证"></a>
## Verify a change

For invalid command arguments, `E_USAGE` uses the first nonempty value of `LC_ALL`, `LC_MESSAGES` or `LANG`. Use `zh`, `zh_CN` or `zh-CN` for Chinese, optionally with a suffix such as `.UTF-8`. Other or missing values select English. Exit status stays 2. Protocol and receipt data stay unchanged.

Run `mise exec -- ./check.sh` from the repository root. See the [product](../crates/judge-workflow) and [native tests](../crates/judge-workflow-tests).

Git changes select production proofs, independent boundary expectations and native checks for branches, execution and certificates. GitHub aggregates original unit records for one fixed candidate.

Worktree management reads paths with special characters using `git worktree list --porcelain -z`, introduced in [Git 2.36](https://github.com/git/git/blob/v2.36.0/Documentation/RelNotes/2.36.0.txt). See `rust-toolchain.toml`, Cargo lockfiles and the mise recipe for the Rust and Verus build settings.

<a id="开发机检查原件"></a>
## Retain local check records

Unit reports, aggregation and troubleshooting use originals registered by Runner. The initial retention window in [retention.json](retention.json) is 24 hours. On first adoption, initialize a missing policy with `mise run harness-setup` and commit it. The host maintains it for other producers even after template options change. Copy long-lived originals to durable storage within the window. The original producer still owns unregistered files from before adoption.

For successful full local checks, Runner reviews readers and handoff obligations after expiry before releasing the fixed path and references for `.chrono-harness/state/collection/check.json`.

Native checks launch builds and tests with `chrono-host-bootstrap native-scratch run PROGRAM [ARG ...]`. Each child gets a private directory via `CHRONO_NATIVE_SCRATCH`. Successful runs are eligible for cleanup after readers exit. Failures and interruptions retain directories for 86400 seconds and active leases keep protecting them. Copy any diagnostics needed later and verify their digests within this window.

Run `mise run harness-maintain-checks` for one maintenance pass. A host with an event service wakes it on business events. Only the coordinator holding the exclusive lease calls the command. The template generates the command alone. Expired outputs with released readers remain on disk until the next successful pass over that directory.

## Switch the project language

On a clean checkout, select English or Simplified Chinese. Commit the answers and generated files together. Check local additions and the translation links before committing.

```sh
uvx --from copier==9.19.1 copier update --vcs-ref :current: --answers-file .chrono-harness/template-answers.yml --skip-answered --ask language
```
