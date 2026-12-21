//! Consume interpreted registration data while the workflow reader owns its endpoint observations.
#![allow(unexpected_cfgs)]
use vstd::prelude::*;

verus! {
pub fn reply_matches(expected: &str, actual: Option<&str>, endpoint_pair_matches: bool) -> (ok: bool)
    ensures ok == (endpoint_pair_matches && match actual {
        Some(id) => id@ == expected@, None => false,
    }),
{
    match actual { Some(id) => expected == id && endpoint_pair_matches, None => false }
}

pub fn admit_replay(requested: bool, confirmed: Option<bool>) -> (admitted: bool)
    ensures admitted == (!requested || confirmed == Some(true)),
{
    !requested || confirmed == Some(true)
}

pub enum ViewResult<T> { Accepted, Reported(T), MissingReplay }

pub fn view_result<T>(error: Option<T>, replay: bool, confirmed: Option<bool>)
    -> (result: ViewResult<T>)
    ensures result == match error {
        Some(e) => ViewResult::Reported(e),
        None => if replay && confirmed != Some(true) {
            ViewResult::MissingReplay
        } else { ViewResult::Accepted },
    },
{
    if let Some(e) = error { return ViewResult::Reported(e); }
    if admit_replay(replay, confirmed) { ViewResult::Accepted } else { ViewResult::MissingReplay }
}

pub open spec fn view_outcome(error: Option<Option<&str>>, replay: bool, confirmed: Option<bool>,
    out: Result<(),String>) -> bool {
    match error {
        Some(Some(s)) => out matches Err(e) && e@ == s@,
        Some(None) => out matches Err(e) && e@ == "invalid registration workflow error"@,
        None => if replay && confirmed != Some(true) {
            out matches Err(e) && e@ == "missing replayed registration view"@
        } else { out.is_ok() },
    }
}

/// An unbound reply must not contribute observations. For a bound reply
/// preserve its facts even if Registration subsequently reports an error.
pub fn admit_view<T,F>(expected: &str, actual: Option<&str>, same_commits: bool,
    facts: Option<T>, record: F, error: Option<Option<&str>>, replay: bool, confirmed: Option<bool>)
    -> (out: Result<(),String>)
    where F: FnOnce(T) -> Result<(),String>,
    requires forall|t:T| facts == Some(t) && same_commits && (actual matches Some(s) && s@ == expected@)
        ==> #[trigger] record.requires((t,)),
    ensures if same_commits && (actual matches Some(s) && s@ == expected@) {
        match facts {
            Some(t) => exists|r:Result<(),String>| #[trigger] record.ensures((t,),r)
                && match r { Err(e) => out == Err::<(),String>(e),
                    Ok(()) => view_outcome(error,replay,confirmed,out) },
            None => view_outcome(error,replay,confirmed,out),
        }
    } else { out matches Err(e) && e@ == "E_PROTOCOL: registration workflow query identity"@ },
{
    if !reply_matches(expected,actual,same_commits) {
        return Err("E_PROTOCOL: registration workflow query identity".to_string());
    }
    if let Some(t) = facts { record(t)?; }
    match view_result(error,replay,confirmed) {
        ViewResult::Reported(Some(s)) => Err(s.to_string()),
        ViewResult::Reported(None) => Err("invalid registration workflow error".to_string()),
        ViewResult::MissingReplay => Err("missing replayed registration view".to_string()),
        ViewResult::Accepted => Ok(()),
    }
}

}

#[cfg(not(verus_keep_ghost))]
use crate::{facts, wire::Request};
#[cfg(not(verus_keep_ghost))]
use crate::{query, routes::Method};
#[cfg(not(verus_keep_ghost))]
use serde::Deserialize;
#[cfg(not(verus_keep_ghost))]
use serde_json::{Value, json};
#[cfg(not(verus_keep_ghost))]
use std::collections::BTreeMap;

#[cfg(not(verus_keep_ghost))]
#[derive(Deserialize)]
pub struct Ambiguity {
    pub repaired: bool,
    pub definitions: Vec<String>,
}
#[cfg(not(verus_keep_ghost))]
#[derive(Deserialize)]
pub struct RemovedOwner {
    pub kind: String,
    pub id: String,
    pub replacement: Result<Option<String>, String>,
}
#[cfg(not(verus_keep_ghost))]
#[derive(Deserialize)]
pub struct Changes {
    pub requests: Result<BTreeMap<String, Option<String>>, String>,
    pub ambiguities: BTreeMap<String, Ambiguity>,
    pub removed_tests: BTreeMap<String, Result<Option<String>, String>>,
    pub removed_owners: Vec<RemovedOwner>,
}
#[cfg(not(verus_keep_ghost))]
#[derive(Deserialize)]
pub struct Registry {
    pub config: Value,
    pub projects: Value,
    pub filemap: Value,
    pub judges: Value,
    pub workflow: Value,
    pub methods: Result<BTreeMap<String, Vec<Method>>, String>,
    pub test_operations: BTreeMap<String, Vec<String>>,
    pub effective_inputs: Result<Value, String>,
    pub changes: Option<Changes>,
    pub conversion: Value,
}

#[cfg(not(verus_keep_ghost))]
#[derive(Default)]
pub struct QueryFacts(Vec<(usize, Vec<Value>)>);

#[cfg(not(verus_keep_ghost))]
impl QueryFacts {
    // verus-boundary a3ecc5a63d4d08c521d32b2b0fa37a9b492a19e14b35793823b14dc57ce1c896 Adapt JSON object and array presence, ownership and header equality for store_processes.
    fn record(&mut self, reader: &facts::Reader, mut extra: Value) -> Result<(), String> {
        let mut original = reader.observation()?;
        let local = original.as_object_mut().map(|header| {
            header
                .remove("processes")
                .and_then(|rows| rows.as_array().map(Vec::len))
        });
        let remote = extra.as_object_mut().map(|header| {
            header.remove("processes").and_then(|rows| match rows {
                Value::Array(records) => Some(records),
                _ => None,
            })
        });
        crate::verified_evidence::store_processes(&mut self.0, local, remote, original == extra)
            .map_err(String::from)
    }

    // verus-boundary 298df98659c5e803dfe5f1f1f7b21c63f51a82b0690aeecdf9f26d320664871b Fetch the final JSON observation and borrow its process array for merge_history.
    pub fn finish(self, reader: &facts::Reader) -> Result<Value, String> {
        let mut observed = reader.observation()?;
        let processes = observed["processes"]
            .as_array_mut()
            .ok_or("E_GIT_FACTS: invalid workflow processes")?;
        crate::verified_evidence::merge_history(processes, self.0)?;
        Ok(observed)
    }

    // verus-boundary 5ee15ac5aa48a5709c4152350ce2a45c5e41a653fda1b6f52e6d17246b64a387 Read endpoint snapshots and decode workflow-views-v1 fields for admit_view with the live Git observation callback.
    pub fn read(
        &mut self,
        req: &Request,
        reader: &facts::Reader,
        replay: bool,
    ) -> Result<Value, String> {
        let base = reader.snapshot(facts::Endpoint::Base)?;
        let current = reader.snapshot(facts::Endpoint::Candidate)?;
        let config = &current.values[&current.effective_path];
        let judges = current
            .values
            .get(
                config["registries"]["judges"]
                    .as_str()
                    .ok_or("missing judges registry")?,
            )
            .ok_or("missing judges document")?;
        let input = json!({"request":req,"replay":replay,
            "originals":[base.originals,current.originals]});
        let raw = query::run(
            req,
            config,
            judges,
            "registration",
            "workflow-views-v1",
            &input,
        )?;
        let mut output: Value = req.decode(&raw)?;
        let same_commits = output["commits"] == json!([req.base.commit, req.candidate.commit]);
        let facts = output
            .as_object_mut()
            .and_then(|object| object.remove("git_facts"))
            .filter(|value| !value.is_null());
        admit_view(
            &req.request_id,
            output["request_id"].as_str(),
            same_commits,
            facts,
            |extra| self.record(reader, extra),
            output.get("error").map(Value::as_str),
            replay,
            output["replayed"].as_bool(),
        )?;
        Ok(output)
    }
}
