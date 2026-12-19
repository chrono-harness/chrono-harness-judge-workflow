#![allow(unexpected_cfgs)]
#[cfg(not(verus_keep_ghost))]
use std::io::Write;
use vstd::prelude::*;

#[cfg(not(verus_keep_ghost))]
fn usage_text() -> &'static str {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .into_iter()
        .filter_map(|key| std::env::var(key).ok())
        .find(|value| !value.is_empty())
        .unwrap_or_default();
    let language = locale.split(['.', '@']).next().unwrap_or_default();
    if chinese_usage(language) {
        include_str!("usage.zh-CN.txt")
    } else {
        include_str!("usage.txt")
    }
}

verus! {
pub fn chinese_usage(language: &str) -> (chinese: bool)
    ensures chinese == (language@ == "zh"@ || language@ == "zh_CN"@ || language@ == "zh-CN"@),
{
    match language {
        "zh" | "zh_CN" | "zh-CN" => true,
        _ => false,
    }
}

pub enum Command { Version, Age, Usage, Evaluate, Delegate }

/// Unrecognized arguments, including platform-native non-UTF-8 values, go to the runner.
pub fn select_command(first: Option<&str>, count: usize) -> (command: Command)
    ensures command == match first {
        Some(s) if s@ == "--version"@ && count == 1 => Command::Version,
        Some(s) if s@ == "check-observation-age"@ => if count == 1 { Command::Age } else { Command::Usage },
        Some(s) if s@ == "evaluate-workflow-v1"@ && count == 1 => Command::Evaluate,
        _ => Command::Delegate,
    },
{
    match first {
        Some(s) if s == "--version" && count == 1 => Command::Version,
        Some(s) if s == "check-observation-age" => {
            if count == 1 { Command::Age } else { Command::Usage }
        },
        Some(s) if s == "evaluate-workflow-v1" && count == 1 => Command::Evaluate,
        _ => Command::Delegate,
    }
}
}

#[cfg(not(verus_keep_ghost))]
fn output_status(result: Result<(), String>) -> std::process::ExitCode {
    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            let _ = writeln!(std::io::stderr().lock(), "{error}");
            2.into()
        }
    }
}

#[cfg(not(verus_keep_ghost))]
fn main() -> std::process::ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match select_command(args.first().and_then(|value| value.to_str()), args.len()) {
        Command::Version => {
            let mut stdout = std::io::stdout().lock();
            let version = env!("CARGO_PKG_VERSION");
            let result = writeln!(stdout, "chrono-judge-workflow {version}")
                .and_then(|()| stdout.flush())
                .map_err(|error| format!("chrono-judge-workflow --version: write stdout: {error}"));
            return output_status(result);
        }
        Command::Usage => {
            eprint!("E_USAGE: {}", usage_text());
            return 2.into();
        }
        Command::Age => {
            return match chrono_judge_workflow::check_observation_age(std::io::stdin().lock()) {
                Ok(()) => 0.into(),
                Err((code, message)) => {
                    eprintln!("{message}");
                    code.into()
                }
            };
        }
        Command::Evaluate => {
            return output_status(chrono_judge_workflow::evaluate_original(
                std::io::stdin().lock(),
                std::io::stdout().lock(),
            ));
        }
        Command::Delegate => {}
    }
    use std::os::unix::process::CommandExt;
    let program = match std::env::current_exe() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("{error}");
            return 2.into();
        }
    };
    let error = std::process::Command::new("chrono-harness")
        .args([
            "judge-command-v1",
            "chrono-judge-workflow",
            env!("CARGO_PKG_VERSION"),
        ])
        .arg(program)
        .args([
            "evaluate-workflow-v1",
            "E_WORKFLOW_INPUT",
            "--admission-result",
        ])
        .args(args)
        .exec();
    eprintln!("chrono-harness judge-command-v1: {error}");
    2.into()
}
