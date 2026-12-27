//! One line per operation. Closing stdin releases the runner's invocation-scoped capabilities.
#![allow(unexpected_cfgs)]
use vstd::prelude::*;

verus! {
/// A runner session reply must end with its delimiter, even when the preceding bytes decode.
pub fn complete_reply(line: &[u8]) -> (complete: bool)
    ensures complete == (line.len() > 0 && line@[line.len() - 1] == 10u8),
{
    !line.is_empty() && line[line.len() - 1] == 10
}

/// Preserve a non-successful status for the native diagnostic, including signals.
pub fn successful_exit<T>(success: bool, status: T) -> (out: Result<(), T>)
    ensures out == if success { Ok(()) } else { Err(status) },
{
    if success { Ok(()) } else { Err(status) }
}
}

#[cfg(not(verus_keep_ghost))]
use serde::{Serialize, de::DeserializeOwned};
#[cfg(not(verus_keep_ghost))]
use std::{
    cell::RefCell,
    io::{BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};
#[cfg(not(verus_keep_ghost))]
struct Pipes {
    input: Option<ChildStdin>,
    output: BufReader<ChildStdout>,
    child: Child,
}
#[cfg(not(verus_keep_ghost))]
pub struct Connection {
    pipes: RefCell<Pipes>,
    operation: &'static str,
}
#[cfg(not(verus_keep_ghost))]
impl Connection {
    // verus-boundary e52d9cbeb5448be35cb7e40d3d363ea059c38fd25768da693b9e9be81d8bc8d5 Spawn the registered command with piped stdin and stdout at the given directory.
    pub fn open(program: &Path, root: &Path, operation: &'static str) -> Result<Self, String> {
        let mut child = Command::new(program)
            .env_remove(chrono_bulk::ENV)
            .arg(operation)
            .current_dir(root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .map_err(|e| format!("chrono-harness {operation}: {e}"))?;
        Ok(Self {
            pipes: RefCell::new(Pipes {
                input: child.stdin.take(),
                output: BufReader::new(child.stdout.take().unwrap()),
                child,
            }),
            operation,
        })
    }
    // verus-boundary b9cfbe226eba9ddce73ca58fce5c0f93c30e3273502c81458deb01151990961e Frame the request, read one line and supply the native JSON decoder to decode_reply.
    pub fn call<T: DeserializeOwned>(&self, request: &impl Serialize) -> Result<T, String> {
        let mut pipes = self.pipes.borrow_mut();
        let input = pipes.input.as_mut().ok_or("runner session closed")?;
        serde_json::to_writer(&mut *input, request).map_err(|e| e.to_string())?;
        input
            .write_all(b"\n")
            .and_then(|()| input.flush())
            .map_err(|e| e.to_string())?;
        let mut line = Vec::new();
        pipes
            .output
            .read_until(b'\n', &mut line)
            .map_err(|e| e.to_string())?;
        crate::verified_evidence::decode_reply(
            &line,
            complete_reply(&line),
            |bytes| {
                serde_json::from_slice::<Result<T, String>>(bytes).map_err(|e| e.to_string())?
            },
            || format!("chrono-harness {}: incomplete reply", self.operation),
        )
    }
    // verus-boundary 743fef8f0ad3bce259e70e1db262070872ebe3b41d85f01282d704878b249e51 Close stdin and pass the OS exit status to successful_exit for the result.
    pub fn finish(self) -> Result<(), String> {
        let mut pipes = self.pipes.borrow_mut();
        drop(pipes.input.take());
        let status = pipes.child.wait().map_err(|e| e.to_string())?;
        successful_exit(status.success(), status)
            .map_err(|status| format!("chrono-harness {}: {status}", self.operation))
    }
}
#[cfg(not(verus_keep_ghost))]
impl Drop for Connection {
    // verus-boundary 2149260faaad0b17986f8ad282a269a99654b69bd67bdf591d95a6d3f3abd789 Release process handles and wait for the child during destruction.
    fn drop(&mut self) {
        let pipes = self.pipes.get_mut();
        drop(pipes.input.take());
        let _ = pipes.child.wait();
    }
}
