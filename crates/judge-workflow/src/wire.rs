//! Fields consumed by workflow. Extra registered fields travel unchanged in replayed originals.
#![allow(unexpected_cfgs)]
use vstd::prelude::*;

verus! {
/// Hash precisely the canonical bytes, preserving the serializer's error.
pub fn digest_canonical<E, F: Fn(Vec<u8>) -> String>(
    bytes: Result<Vec<u8>, E>, hash: F,
) -> (out: Result<String, E>)
    requires match bytes { Ok(b) => hash.requires((b,)), Err(_) => true },
    ensures match bytes {
        Ok(b) => match out { Ok(digest) => hash.ensures((b,), digest), Err(_) => false },
        Err(error) => out == Err::<String, E>(error),
    },
{
    match bytes { Ok(b) => Ok(hash(b)), Err(error) => Err(error) }
}
}

#[cfg(not(verus_keep_ghost))]
use crate::session::Connection;
#[cfg(not(verus_keep_ghost))]
use serde::{Deserialize, Serialize};
#[cfg(not(verus_keep_ghost))]
use serde_json::Value;
#[cfg(not(verus_keep_ghost))]
use sha2::{Digest, Sha256};
#[cfg(not(verus_keep_ghost))]
use std::{cell::OnceCell, collections::BTreeMap, path::PathBuf};

#[cfg(not(verus_keep_ghost))]
type Other = BTreeMap<String, Value>;
#[cfg(not(verus_keep_ghost))]
// verus-boundary 64dc7c2a385c8588954869cc40fc89cb4924a418b3de02acc8e81f3c6f0fe037 Delegate hashing and hexadecimal encoding of the supplied bytes to sha2 and hex.
pub fn sha256(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}
#[cfg(not(verus_keep_ghost))]
// verus-boundary b5f1b7a8579f5c75e03791ccc990eb3ed641b6aa879d2d6492a4131c2cd1437c Delegate JSON canonicalization and serialization errors to serde_jcs.
pub fn canonical<T: Serialize>(value: &T) -> Result<Vec<u8>, String> {
    serde_jcs::to_vec(value).map_err(|e| e.to_string())
}
#[cfg(not(verus_keep_ghost))]
// verus-boundary 0e753cb4137326ba364e75e6a7bff1d80680a60a95e2c93681ed58bbda5807be Connect the serde_jcs result and the sha2 callback through digest_canonical.
pub fn digest<T: Serialize>(value: &T) -> Result<String, String> {
    digest_canonical(canonical(value), |bytes| sha256(&bytes))
}
#[cfg(not(verus_keep_ghost))]
#[derive(Deserialize, Serialize)]
pub struct Endpoint {
    pub commit: String,
    pub tree: String,
    pub root: PathBuf,
}
#[cfg(not(verus_keep_ghost))]
#[derive(Deserialize, Serialize)]
pub struct Registries {
    pub digest: String,
    #[serde(flatten)]
    other: Other,
}
#[cfg(not(verus_keep_ghost))]
#[derive(Deserialize, Serialize)]
pub struct Original {
    pub path: PathBuf,
    pub sha256: String,
}
#[cfg(not(verus_keep_ghost))]
#[derive(Deserialize, Serialize)]
pub struct Program {
    pub path: String,
    pub sha256: String,
    #[serde(flatten)]
    other: Other,
}
#[cfg(not(verus_keep_ghost))]
#[derive(Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "kebab-case")]
pub enum Scope {
    Unit { unit: String },
    Collect { manifest: String },
}
#[cfg(not(verus_keep_ghost))]
#[derive(Deserialize, Serialize)]
pub struct Request {
    pub base: Endpoint,
    pub candidate: Endpoint,
    pub registries: Registries,
    pub context: Original,
    pub runner: Program,
    pub delta: Value,
    pub impact: Value,
    pub request_id: String,
    pub judge_id: String,
    pub config_path: String,
    pub prior_results: Vec<Response>,
    pub observations: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<Scope>,
    #[serde(flatten)]
    other: Other,
    #[serde(skip)]
    bound_runner: OnceCell<Result<PathBuf, String>>,
    #[serde(skip)]
    artifacts: OnceCell<Result<Connection, String>>,
    #[serde(skip)]
    evidence: OnceCell<Result<Connection, String>>,
}
#[cfg(not(verus_keep_ghost))]
impl Request {
    // verus-boundary 33a8ca08157e500791671af95b45689e1695a3ab30800fe8542ef1ba2f7eee0b Memoize the installed runner lookup against the host PATH in OnceCell.
    pub fn runner_path(&self) -> Result<&std::path::Path, String> {
        self.bound_runner
            .get_or_init(|| {
                let search =
                    std::env::var_os("PATH").ok_or("E_EXECUTABLE_BINDING: missing judge PATH")?;
                crate::installed_judge::bound_runner(
                    &self.candidate.root,
                    &search,
                    &self.runner.sha256,
                )
            })
            .as_deref()
            .map_err(Clone::clone)
    }

    // verus-boundary 1415b9cd2f4050a2b25ce5498a3d745ac38b766b596a8d29f48bb8153b1fdcd8 Reuse a retained-artifacts-v1 process and send the supplied JSON operation.
    pub fn artifact<T: serde::de::DeserializeOwned>(&self, op: Value) -> Result<T, String> {
        self.artifacts
            .get_or_init(|| {
                Connection::open(
                    self.runner_path()?,
                    &self.candidate.root,
                    "retained-artifacts-v1",
                )
            })
            .as_ref()
            .map_err(Clone::clone)?
            .call(&op)
    }
    // verus-boundary 7e092505d120a34418476a5a0cf5bb610fe69689ff837f92400d87aabdc80bca Reuse a judge-evidence-v1 process and send the supplied JSON operation.
    pub fn evidence<T: serde::de::DeserializeOwned>(&self, op: Value) -> Result<T, String> {
        self.evidence
            .get_or_init(|| {
                Connection::open(
                    self.runner_path()?,
                    &self.candidate.root,
                    "judge-evidence-v1",
                )
            })
            .as_ref()
            .map_err(Clone::clone)?
            .call(&op)
    }
    // verus-boundary aace11ad19e7dacbcb0a570fd756de283cd566188686d029069f39371caa342d Decode UTF-8 and request JSON deserialization over the evidence session.
    pub fn decode<T: serde::de::DeserializeOwned>(&self, bytes: &[u8]) -> Result<T, String> {
        let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
        self.evidence(serde_json::json!({"operation":"decode-json","text":text}))
    }
    // verus-boundary 4820002ec621135bc3b7da20cbcbe51c776ce17b628dcb75166b6d46d6d98caa Take native session handles and submit the child close callbacks to close_in_order.
    pub fn finish(&mut self) -> Result<(), String> {
        use crate::verified_evidence::{close_in_order, close_opened};
        close_in_order(
            close_opened(self.evidence.take(), Connection::finish),
            || close_opened(self.artifacts.take(), Connection::finish),
        )
    }
}
#[cfg(not(verus_keep_ghost))]
#[derive(Clone, Deserialize, Serialize, PartialOrd, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Pass,
    Warn,
    Fail,
    Error,
}
#[cfg(not(verus_keep_ghost))]
#[derive(Deserialize, Serialize)]
pub struct Response {
    pub judge_id: String,
    pub request_id: String,
    pub status: Status,
    pub outputs: BTreeMap<String, Value>,
    #[serde(flatten)]
    other: Other,
}
#[cfg(not(verus_keep_ghost))]
#[derive(Deserialize, Serialize)]
pub struct Process {
    pub argv: Vec<String>,
    pub cwd: PathBuf,
    pub environment: BTreeMap<String, String>,
    pub stdin_sha256: String,
    pub stdout_sha256: String,
    pub stderr_sha256: String,
    pub stdout_bytes: Vec<u8>,
    pub executable: PathBuf,
    pub sha256: String,
    #[serde(flatten)]
    other: Other,
}
#[cfg(not(verus_keep_ghost))]
#[derive(Deserialize, Serialize)]
pub struct Tool {
    pub program: String,
    pub path: PathBuf,
    pub sha256: String,
    pub version: Process,
    #[serde(flatten)]
    other: Other,
}
