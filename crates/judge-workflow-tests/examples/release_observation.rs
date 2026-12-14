//! Admission of the error observed from the release binary's observation-age probe.
#![allow(unexpected_cfgs)]
#[cfg(not(verus_keep_ghost))]
use vstd::prelude::verus;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

verus! {
pub fn accepts(exit: &str, diagnostic: &str) -> (accepted: bool)
    ensures accepted == (exit@ == "2"@ && diagnostic@ == "E_BRANCH_CONTEXT: missing observed_at"@),
{
    exit == "2" && diagnostic == "E_BRANCH_CONTEXT: missing observed_at"
}
}

#[cfg(not(verus_keep_ghost))]
fn main() -> std::process::ExitCode {
    let values: Vec<_> = std::env::args().skip(1).collect();
    if values == ["--build"] {
        if let Err(e) = release_build::build() {
            eprintln!("{e}");
            return std::process::ExitCode::FAILURE;
        }
        return std::process::ExitCode::SUCCESS;
    }
    if let Err(e) = observe(&values) {
        eprintln!("{e}");
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}

#[cfg(not(verus_keep_ghost))]
fn observe(values: &[String]) -> Result<(), String> {
    if let [exit, diagnostic] = values {
        if accepts(exit, diagnostic) {
            return Ok(());
        }
        Err(format!(
            "Unexpected release observation: exit {exit}, diagnostic {diagnostic:?}"
        ))
    } else {
        Err("usage: release_observation EXIT DIAGNOSTIC".into())
    }
}

#[cfg(not(verus_keep_ghost))]
mod release_build {
    use std::{
        env, fs,
        io::Write,
        path::{Path, PathBuf},
        process::{Command, Stdio},
    };
    type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
    type Run<'a> = dyn FnMut(&mut Command, &[u8]) -> Result<(i32, Vec<u8>, Vec<u8>)> + 'a;
    fn exercise(binary: &Path, temp: &Path, run: &mut Run<'_>) -> Result<()> {
        let mut cmd = Command::new(binary);
        cmd.arg("--version");
        let (code, stdout, stderr) = run(&mut cmd, b"")?;
        std::io::stdout().write_all(&stdout)?;
        std::io::stderr().write_all(&stderr)?;
        if code != 0 {
            return Err(format!("{cmd:?} exited {code}").into());
        }
        let mut cmd = Command::new(binary);
        cmd.arg("check-observation-age");
        let (code,stdout,stderr)=run(&mut cmd,b"{\"context\":{\"branch_started_at\":\"2026-01-01T00:00:00Z\",\"observed_at\":\"2026-01-01T00:00:00Z\"},\"workflow\":{\"staleness\":{\"max_age_hours\":0}}}\n")?;
        std::io::stdout().write_all(&stdout)?;
        std::io::stderr().write_all(&stderr)?;
        if code != 0 {
            return Err(format!("{cmd:?} exited {code}").into());
        }
        let mut cmd = Command::new(binary);
        cmd.arg("check-observation-age");
        let (code, stdout, stderr) = run(&mut cmd, b"{}\n")?;
        std::io::stdout().write_all(&stdout)?;
        fs::write(temp.join("observation-error"), &stderr)?;

        super::observe(&[
            code.to_string(),
            std::str::from_utf8(&stderr)?
                .trim_end_matches('\n')
                .to_string(),
        ])?;
        Ok(())
    }

    pub(super) fn build() -> Result<()> {
        let temp = PathBuf::from(env::var("RUNNER_TEMP")?);
        let root = PathBuf::from(env::var("CARGO_TARGET_DIR")?).join("release");
        let binary = root.join("chrono-judge-workflow");
        exercise(&binary, &temp, &mut |cmd, input| {
            let mut child = cmd
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()?;
            let write = child.stdin.take().unwrap().write_all(input);
            let out = child.wait_with_output()?;
            write?;
            Ok((
                out.status.code().ok_or("child terminated by signal")?,
                out.stdout,
                out.stderr,
            ))
        })?;
        let dist = temp.join("dist");
        fs::create_dir(&dist)?;
        let platform = env::var("PLATFORM")?;
        fs::copy(
            binary,
            dist.join(format!("chrono-judge-workflow-{platform}")),
        )?;

        Ok(())
    }

    #[test]
    fn release_calls_use_the_actual_sample_and_check_outputs() -> Result<()> {
        let root = env::temp_dir().join(format!("judge-workflow-release-{}", std::process::id()));
        let temp = root.as_path();
        fs::create_dir(temp)?;
        let binary = Path::new("/release/program");
        let mut calls = 0;
        let mut mock = |cmd: &mut Command, input: &[u8]| -> Result<_> {
            calls += 1;
            assert_eq!(cmd.get_program(), binary);
            match calls {
                1 => {
                    assert_eq!(cmd.get_args().collect::<Vec<_>>(), ["--version"]);
                    assert_eq!(input, b"");
                    Ok((0, b"".to_vec(), b"".to_vec()))
                }
                2 => {
                    assert_eq!(
                        cmd.get_args().collect::<Vec<_>>(),
                        ["check-observation-age"]
                    );
                    let request: serde_json::Value = serde_json::from_slice(input)?;
                    assert_eq!(
                        request["context"],
                        serde_json::json!({"branch_started_at":"2026-01-01T00:00:00Z","observed_at":"2026-01-01T00:00:00Z"})
                    );
                    Ok((0, b"".to_vec(), b"".to_vec()))
                }
                3 => {
                    assert_eq!(
                        cmd.get_args().collect::<Vec<_>>(),
                        ["check-observation-age"]
                    );
                    assert_eq!(input, b"{}\n");
                    Ok((
                        2,
                        b"".to_vec(),
                        b"E_BRANCH_CONTEXT: missing observed_at\n".to_vec(),
                    ))
                }
                _ => panic!("unexpected release process"),
            }
        };
        exercise(binary, temp, &mut mock)?;
        assert_eq!(calls, 3);
        let mut failed = 0;
        let result = exercise(binary, temp, &mut |_, _| {
            failed += 1;
            Ok((7, Vec::new(), Vec::new()))
        });
        assert!(result.is_err());
        assert_eq!(failed, 1);
        fs::remove_dir_all(temp)?;
        Ok(())
    }
}
