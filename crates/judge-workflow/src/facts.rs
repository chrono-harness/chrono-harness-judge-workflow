#![allow(unexpected_cfgs)]
use vstd::prelude::*;

verus! {
pub enum Endpoint { Base, Candidate }

/// Both snapshot consumers name the same ordered endpoints in the runner protocol.
pub fn endpoint_name(endpoint: Endpoint) -> (name: &'static str)
    ensures match endpoint {
        Endpoint::Base => name@ == "base"@,
        Endpoint::Candidate => name@ == "candidate"@,
    },
{
    match endpoint { Endpoint::Base => "base", Endpoint::Candidate => "candidate" }
}
}

#[cfg(not(verus_keep_ghost))]
use crate::{session::Connection, wire::Request};
#[cfg(not(verus_keep_ghost))]
use serde::{Deserialize, de::DeserializeOwned};
#[cfg(not(verus_keep_ghost))]
use serde_json::{Value, json};
#[cfg(not(verus_keep_ghost))]
use std::{collections::BTreeMap, path::Path};
#[cfg(not(verus_keep_ghost))]
pub struct Reader {
    session: Connection,
    pub bound: bool,
}
#[cfg(not(verus_keep_ghost))]
#[derive(Deserialize)]
pub struct Snapshot {
    pub values: BTreeMap<String, Value>,
    pub originals: BTreeMap<String, String>,
    pub effective_path: String,
}
#[cfg(not(verus_keep_ghost))]
impl Reader {
    // verus-boundary 4ac7af93fc88cba2d170526968b27ca3e16054a49d4abb027d1e8ed56315f8a8 Serialize the bound request and open the runner session at its candidate root.
    pub fn for_request(req: &Request) -> Result<Self, String> {
        Self::open(
            req.runner_path()?,
            &req.candidate.root,
            json!({"mode":"request","request":req}),
        )
    }
    // verus-boundary b7e8d1db3c144e64cf9dea540518cf5113ca78aa380e5a24fbab8fbf0976bef0 Open the history protocol using the host PATH and supplied repository directory.
    pub fn legacy(root: &Path) -> Result<Self, String> {
        Self::open(Path::new("chrono-harness"), root, json!({"mode":"history"}))
    }
    // verus-boundary 5934e32098dc4e28cb7016887923be761ef05165b821f89e3e98f717b9f7d3b5 Spawn git-facts-v1 and deserialize the runner's binding response.
    fn open(program: &Path, root: &Path, header: Value) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Open {
            bound: bool,
        }
        let session = Connection::open(program, root, "git-facts-v1")?;
        let Open { bound } = session.call(&header)?;
        Ok(Self { session, bound })
    }
    // verus-boundary 2f41f3959da59999fcb3924d33d2e6eec358f8b11e54ff3d0383017c6b28ab50 Forward a JSON request and decode its typed response through the runner session.
    pub fn call<T: DeserializeOwned>(&self, op: Value) -> Result<T, String> {
        self.session.call(&op)
    }
    // verus-boundary 24d3592d2a704a1af41be9ac7b53ccb2accba0e03ea1c5f19f2c361401273c28 Ask the runner for the tree of the supplied commit.
    pub fn verify_oid(&self, commit: &str) -> Result<String, String> {
        self.call(json!({"op":"verify-commit","commit":commit}))
    }
    // verus-boundary d1498402210084d1e40b723b1d567e548d199487e8287888ac8ebc4699c363ee Serialize a registry-snapshot request with the proved endpoint_name.
    pub fn snapshot(&self, endpoint: Endpoint) -> Result<Snapshot, String> {
        self.call(json!({"op":"registry-snapshot","endpoint":endpoint_name(endpoint)}))
    }
    // verus-boundary 04f496a7b7048252f253c161a2b9d12c1893a18bcbcc2e7d012bc5999322f9e1 Read the current observation from the runner session.
    pub fn observation(&self) -> Result<Value, String> {
        self.call(json!({"op":"observation"}))
    }
    // verus-boundary e46c87d0445035b035255c8a1581d6051df9fac4543884b57ba87b40a0b93a9f Close the Git facts process and propagate the session result.
    pub fn finish(self) -> Result<(), String> {
        self.session.finish()
    }
}
