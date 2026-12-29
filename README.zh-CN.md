# chrono-harness-judge-workflow

[English](README.md) · [安装与检查](.chrono-harness/USAGE.zh-CN.md) · [规范译文](spec/catalog.zh-CN.json) · [贡献指南](CLAUDE.zh-CN.md)

判断分支、集成证据与退役条件。

在仓库根目录运行 `mise exec -- ./check.sh`。本仓的 mise 配置固定 Verus 版本，检查按变更验证分支、执行和证书及其消费者。

Workflow 可用核验文件接收准备好的判定请求，并交接双端登记、计划和回执。Git 事实会话仍按原次序应答。 请求和响应各自按编码后的长度选择通道。达到 64 MiB 或超出更小的管道预算时，使用调用方通过 `CHRONO_BULK_V1` 指定的私有目录。解码前核对操作、长度、文件身份与 SHA-256。进程成功后才接受响应文件，保留业务检查，失败时不重跑命令。

## 检查本地分支上下文的有效期

[安装](.chrono-harness/USAGE.zh-CN.md)后，工作树生产者可调用 `chrono-judge-workflow check-observation-age`，通过标准输入提交一份 JSON。

```sh
mise exec -- chrono-judge-workflow check-observation-age <<'JSON'
{"context":{"branch_started_at":"2026-01-01T00:00:00Z","observed_at":"2026-01-01T01:00:00Z"},"workflow":{"staleness":{"max_age_hours":1}}}
JSON
```

程序只比较调用方给出的 UTC 时间。有效期边界包含等于上限的时刻。有效时退出 0，过期时退出 1，输入或调用有误时退出 2。标准错误保存过期或失败的原因。

将同一天的观察时间改为 `01:00:01Z`，应退出 1。完整判定还会检查集成义务。

## 恢复被拒绝的候选

- `E_BRANCH_CONTEXT` 提示核对 UTC 字段、顺序、阈值和来源。保留原始事件和检测报告。
- 功能分支触发 `E_BRANCH_STALE` 时，保全改动后按本仓规则从最新 `dev` 重建并复验。功能分支的阈值为 3 个提交和 24 小时时，恰好等于上限可通过新鲜度检查。落后 4 个提交或年龄达到 25 小时均会被拒绝。集成分支的检查记录过期时，重新执行检查。
- 遇到 `E_INTEGRATION_REQUIRED` 时补齐集成记录。遇到 `E_INTEGRATION_MISMATCH` 时逐项对照基线、最终树、登记摘要、工具、执行与测试结果，复验受影响输入。

## 分支来源如何影响判定

选择 CI 的 `full_contexts.worktree_origin.source = "github-branch-publication"` 时，宿主在 GitHub 生成的 PR 合并提交上执行集成检查。判官从原始事件和检测报告核对投稿仓库、分支、目标、运行和合并提交的两个父节点。输出保留实际投稿分支，并以 `branch.source = "github-branch-publication"` 标识该次检查。普通本地检出使用宿主登记的工作分支角色。两种来源都执行宿主登记的新鲜度与集成测试检查。

除 `target_branch` 外，集成目标名称须在 `integration_prefix` 后带非空后缀。PR 和推送分别在原生 v2 CI 配置的 `collection.pull_request_branches` 和 `collection.push_branches` 中登记完整名称。要覆盖 `integration/release/next` 等所有合法分支，将工作流前缀设为 `integration/`，并在两个列表中都登记 `integration/**`。仅在推送列表登记该模式不能启用集成目标。检测器与准备报告的摘要须同时匹配固定候选提交中的配置原文。功能分支的 PR 仍须提供原始发布与合并证据。按单元执行时，只有全局收集才能完成集成验收。

当 `run_kind=integration` 且来源为本地工作树或已核验的同仓 PR 时，登记前缀 `integration/` 下的集成分支可以超过功能分支的年龄和落后数阈值。源分支必须不同于 `target_branch`，且不能同时匹配功能分支前缀。判官仍记录年龄和落后数并核对祖先。功能分支的 PR 和外仓贡献仍受两项阈值约束。复用检查结果时，`max_age_hours` 限制从原始 `observed_at` 起经过的时间。调用 `check-observation-age` 时提供 `context.branch_ref`、`context.run_kind`、工作流的两个前缀和 `target_branch`。复查缓存时，在 `context` 和 `workflow` 同级提供十进制字符串 `current_observation.unix_timestamp_nanos`。省略当前时间时只判定原始观察。

目标分支的原生推送按实际 before/after 执行代码检查。判官核对仓库、目标、检测报告和摘要绑定的上下文，再使用本轮的执行、测试、成本和过渡证据。全局结果为 `push_delta`，单元只贡献结果。原生证据缺失或冲突时拒绝推送上下文。

选择支持 `github-fixed-head-publication` 的 [CI 检测器](https://github.com/chrono-harness/chrono-harness-ci/issues/388) 后，同仓 PR 在原目标和分叉点均等于受检基线时，可用检测记录中该 head 的推送时间计龄。判官核对活动、提交与时间顺序，输出保留 `branch_started_at` 和 `head_publication`。例如功能分支已发布 44 小时，最新提交推送仅 7 秒，年龄即 7 秒。超过宿主时限仍会被拒绝。缺少该推送记录时仍用分支创建时间。

## 工具与证据

完整工作流通过项目判官的公开命令解释执行结果和验证收集证据。宿主从 chrono-harness-judge-projects 安装支持 `read-results-v1` 和 `check-collection-v1` 的发行。宿主可以在 tools 登记内用 ID `chrono-judge-projects` 指定 program。使用默认项目判官的宿主直接复用其登记的可执行路径和摘要。两项登记都缺席时，查询使用登记的执行环境 PATH。普通结果和历史凭证均以项目判官输出的规范化结果计算摘要。单独的分支有效期查询可直接运行。

workflow 使用宿主固定的 `chrono-judge-routes` 核对原始执行计划和操作回执。集成证据与交付复核都使用同一发行的 `check-plan-receipts-v1`、`plan-context-v1` 和 `collection-plan-v1`。计划顺序、回执匹配和参数展开由 routes 解释。workflow 核对交付上下文、测试完成情况、收集义务和原始报告，再产生工作流判定。

完整工作流还调用已固定的 registration 发行中的 `workflow-views-v1`。两个端点的原始登记从宿主指定提交读取。registration 解释登记、输入和退役声明，workflow 使用实际执行结果、旧成本和原始报告判定集成与交付。

分支历史核对使用 runner 的 `git-facts-v1` 操作 `reachable-difference-count`。两个固定提交分别作为 `include` 和 `exclude`。返回值为仅从前者可达的提交数，计入合并历史的所有父提交。判官用零判断祖先关系，并用同一计数检查落后阈值。本地工作树从原分叉点计数。核验 GitHub 发布来源后，PR 检查计算固定基线中候选尚未包含的提交数。两种来源均须证明原分叉点是共同祖先，浅历史完整，年龄符合宿主阈值。宿主升级工作流判官时须同时选择提供该操作的 runner。

本仓的生产清单、测试清单和锁文件仅引用本仓与第三方 Rust 包。完整判官从启动环境的 PATH 选择宿主安装的 `chrono-harness`。接受请求后，工作流判官核对该文件的 SHA-256 与请求中的 runner 摘要，随后使用固定的安装路径 读取固定 Git 事实、核对封存请求和原进程回执，并在交付复核期间保护原件。分支有效期查询仍可单独使用。两个提交端点、注册的工具和 SHA-256、证书中的结果摘要及各判官的原始进程继续参与集成与交付判定。

交付证书按 registration 返回的有效输入标识核对摘要。无标识字段时核对端点摘要，标记为 `chrono-effective-input-identity/v2` 时核对标识、schema 和端点的联合摘要；未知标识报错。

## 维护规范

在实现 PR 中更新行为、验收条件和前置依赖。按 ID 和验收项顺序同步[中文译文](spec/catalog.zh-CN.json)与[英文原件](spec/catalog.json)，验收绑定使用英文原件。在[组织入口](https://github.com/chrono-harness/chrono-harness-main)运行 `mise exec -- chrono-spec list judge-workflow` 浏览索引指定版本的条款。参阅 [SPEC 协议](https://github.com/chrono-harness/chrono-harness-main/blob/dev/spec/graph.md)。
