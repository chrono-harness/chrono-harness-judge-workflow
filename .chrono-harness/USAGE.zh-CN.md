# chrono-harness-judge-workflow 使用说明

[English](USAGE.md) · [产品指南](../README.zh-CN.md) · [规范译文](../spec/catalog.zh-CN.json) · [贡献指南](../CLAUDE.zh-CN.md)

## 安装与恢复

组件的用途、开发仓库和示例见 [Chrono Harness 用户与开发者入口](https://github.com/chrono-harness/chrono-harness-main)。

判断分支、集成证据与退役条件。

开发分支为 `dev`。日常 PR 合入开发分支，正式版从 `main` 发布。

首次检出运行 `mise trust` 和 `mise run harness-setup`。普通安装为每个选定的 Chrono 命令解析最新正式版。[安装请求](installer/request.json) 采用[模板答案](template-answers.yml)中的 `stable`。使用 `tool_versions` 单独指定版本时同步更新两处。[mise 选版配置](../.config/mise/conf.d/selected-chrono-harness.toml) 读取本次安装收据中的版本和平台摘要。

临时运行 `CHRONO_TOOL_CHANNEL=preview mise run harness-setup` 试用预览版，也可以指定 `stable` 或精确的 `v` 标签。再次运行普通安装即可恢复本仓选择。[CI](ci/install.sh) 使用固定组件 Action 和登记配方，实际版本见该次检查记录。

开始任务时运行 `mise run harness-setup` 刷新根指南，成功后重新阅读本仓的 `AGENTS.md` 或 `CLAUDE.md`。完整规则和本仓开发步骤见根 [CLAUDE.md](../CLAUDE.md)。

处理 PR 时查看工具返回的提醒，运行 `mise exec -- chrono-pr pr-status --pr NUMBER --head-sha SHA` 查询 GitHub。

## 工作树自动维护

在主检出运行 `mise run harness-setup` 会安装[固定版本](maintenance-worker.toml)的维护程序，每两小时检查一次[本仓登记](cleanup.json)。关联工作树连续闲置六小时后，维护程序核对使用者并先保全源码。原分支保持不变。未解除保护的目录继续保留。需要恢复时按[工作树恢复说明](https://github.com/chrono-harness/chrono-harness-worktree/blob/v0.1.36/README.md#到期工作树在哪一轮进入清理)读取回执中的原提交、暂存和工作区引用。

CI 和关联检出跳过安装。`CHRONO_WORKTREE_TIMER=off mise run harness-setup` 只跳过本次安装。停用已有服务请从主检出执行 `mise exec -- chrono-worktree host-maintenance-uninstall --host-root . --label-prefix chrono.worktree`。

## 本仓验证

命令参数有误时，`E_USAGE` 提示依次读取 `LC_ALL`、`LC_MESSAGES`、`LANG` 的第一个非空值。`zh`、`zh_CN` 和 `zh-CN` 使用中文，可带 `.UTF-8` 等后缀。其他值或未设置时使用英文。退出码仍为 2，协议和回执内容不变。

产品位于 [`crates/judge-workflow`](../crates/judge-workflow)。原生测试位于 [`crates/judge-workflow-tests`](../crates/judge-workflow-tests)。在仓库根目录运行 `mise exec -- ./check.sh` 按 Git 变更选择分支、执行和证书的生产证明、独立边界预期及原生检查。GitHub 汇总读取固定候选的单元原件。

工作树管理依赖 Git 2.36 引入的 `git worktree list --porcelain -z`，用于读取含特殊字符的路径。Rust 与 Verus 的构建配方由 `rust-toolchain.toml`、Cargo 锁文件和 mise 安装配方指定。[Git 2.36 发行说明](https://github.com/git/git/blob/v2.36.0/Documentation/RelNotes/2.36.0.txt)

## 开发机检查原件

本地检查使用 runner 登记的原件供单元报告、汇总和排错读取。保留期限由本仓 `.chrono-harness/retention.json` 决定，初始窗口为 24 小时。首次启用时运行 `mise run harness-setup` 初始化缺失的策略，并将该文件提交到本仓。以后由宿主管理，切换模板选项时仍可供其他生产者使用。需要长期使用的报告和原件应在窗口内复制到持久存储。维护回收已经到期且引用已释放的原件。启用前生成的未登记文件由原生产者负责。

本仓选择下列成功的本地完整检查报告。到期后，runner 会核对读者和交接义务，再释放报告的固定路径和引用。

- `.chrono-harness/state/collection/check.json`

原生检查入口用 `chrono-host-bootstrap native-scratch run PROGRAM [ARG ...]` 启动编译或测试。子程序从 `CHRONO_NATIVE_SCRATCH` 取得本次专用目录。成功且读者退出后即可回收；失败或中断的目录保留 86400 秒，仍持租约时继续保全。需要留存的诊断应在窗口内转存并核对摘要。

运行 `mise run harness-maintain-checks` 可执行一轮本仓已选的维护。宿主已将此命令接入事件维护服务时，业务事件唤醒服务，由持有协调者独占租约的进程调用它。模板只生成这条命令。保留期届满且读者已释放的产物，由下一次成功处理该目录的维护轮次回收。长期没有事件或显式维护时，已到期的产物会继续占用磁盘。

## 切换项目语言

要切换项目语言，在干净的工作区运行以下命令选择英文或简体中文。将生成文件和答案一起提交。

```sh
uvx --from copier==9.19.1 copier update --vcs-ref :current: --answers-file .chrono-harness/template-answers.yml --skip-answered --ask language
```
