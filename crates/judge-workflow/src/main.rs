#![allow(unexpected_cfgs)]
#[cfg(not(verus_keep_ghost))]
use std::io::Write;
use vstd::prelude::*;

#[cfg(not(verus_keep_ghost))]
// verus-boundary c548a719856689d870499ceca9ca176b1917e7ec789caf4cc30498e326b4a734 Read locale environment variables and return the help file selected by usage_locale and chinese_usage.
fn usage_text() -> &'static str {
    let all = std::env::var("LC_ALL").ok();
    let messages = std::env::var("LC_MESSAGES").ok();
    let lang = std::env::var("LANG").ok();
    let locale = usage_locale(all.as_deref(), messages.as_deref(), lang.as_deref());
    let language = locale.split(['.', '@']).next().unwrap_or_default();
    if chinese_usage(language) {
        include_str!("usage.zh-CN.txt")
    } else {
        include_str!("usage.txt")
    }
}

verus! {
pub open spec fn has_locale(value: Option<&str>) -> bool {
    value.is_some() && value.unwrap()@.len() > 0
}

pub fn usage_locale<'a>(all: Option<&'a str>, messages: Option<&'a str>, lang: Option<&'a str>)
    -> (locale: &'a str)
    ensures locale@ == if has_locale(all) { all.unwrap()@ }
        else if has_locale(messages) { messages.unwrap()@ }
        else if has_locale(lang) { lang.unwrap()@ } else { ""@ },
{
    if let Some(v) = all { if !v.is_empty() { return v; } }
    if let Some(v) = messages { if !v.is_empty() { return v; } }
    if let Some(v) = lang { if !v.is_empty() { return v; } }
    ""
}

pub fn output_result<E>(result: Result<(), E>) -> (out: (u8, Option<E>))
    ensures out == match result { Ok(()) => (0u8, None), Err(e) => (2u8, Some(e)) },
{
    match result { Ok(()) => (0, None), Err(e) => (2, Some(e)) }
}

pub fn chinese_usage(language: &str) -> (chinese: bool)
    ensures chinese == (language@ == "zh"@ || language@ == "zh_CN"@ || language@ == "zh-CN"@),
{
    str::eq(language, "zh") || str::eq(language, "zh_CN") || str::eq(language, "zh-CN")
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
// verus-boundary 7fa7f85f39873008d989fc9a74a9e6fd9e946329b732bdbb9fe36993a4b5d516 Write the diagnostic from output_result to stderr and convert its code to an OS exit status.
fn output_status(result: Result<(), String>) -> std::process::ExitCode {
    let (code, diagnostic) = output_result(result);
    if let Some(error) = diagnostic {
        let _ = writeln!(std::io::stderr().lock(), "{error}");
    }
    code.into()
}

#[cfg(not(verus_keep_ghost))]
// verus-boundary 27c089d1247210b25ca61f2929648ef2cabd75e5f3e30ef543e8be80eef4b73d Read OS arguments and dispatch select_command to the version stream, age reader, workflow evaluator or runner exec.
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
            let input = std::io::stdin().lock();
            let output = std::io::stdout().lock();
            return output_status(
                chrono_bulk::Receiver::from_env(
                    "evaluate-workflow-v1",
                    chrono_bulk::MAX_BYTES,
                    chrono_bulk::MAX_BYTES,
                )
                .and_then(|peer| match peer {
                    None => chrono_judge_workflow::evaluate_original(input, output),
                    Some(peer) => {
                        let bytes = peer.read(input)?;
                        let mut report = Vec::new();
                        chrono_judge_workflow::evaluate_original(bytes.as_slice(), &mut report)?;
                        peer.write(output, &report)
                    }
                }),
            );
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
