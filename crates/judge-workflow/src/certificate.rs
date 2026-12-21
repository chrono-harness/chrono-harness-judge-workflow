//! Producer branch metadata shared by the integration writer and delivery reader.
//! The certificate preserves the producer branch, fork point and observation times
//! so a later delivery can compare the same fields against the retained integration run.
#![allow(unexpected_cfgs)]
use vstd::contrib::exec_spec::ExecSpecSeqIsPrefixOf;
#[cfg(not(verus_keep_ghost))]
use vstd::prelude::verus;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

verus! {
/// Compare the retained projection in the same order that the writer copies it.
pub fn producer_fields() -> (fields: [&'static str; 4])
    ensures fields[0]@ == "branch_ref"@, fields[1]@ == "fork_point"@,
        fields[2]@ == "branch_started_at"@, fields[3]@ == "observed_at"@,
{
    ["branch_ref", "fork_point", "branch_started_at", "observed_at"]
}

pub open spec fn is_state_path(path: Seq<u8>) -> bool {
    ".chrono-harness/state/".spec_bytes().is_prefix_of(path)
}

pub fn state_path(path: &str) -> (within: bool)
    ensures within == is_state_path(path.spec_bytes()),
{
    let prefix = ".chrono-harness/state/".as_bytes();
    let bytes = path.as_bytes();
    proof {
        assert(prefix.deep_view() =~= prefix@);
        assert(bytes.deep_view() =~= bytes@);
    }
    prefix.exec_is_prefix_of(bytes)
}
}

#[cfg(verus_keep_ghost)]
use vstd::string::StringSliceAdditionalSpecFns;

#[cfg(not(verus_keep_ghost))]
use crate::projects::{self, ProjectEvidence};
#[cfg(not(verus_keep_ghost))]
use crate::registration::Registry;
#[cfg(not(verus_keep_ghost))]
use crate::routes::{self, Execution};
#[cfg(not(verus_keep_ghost))]
use crate::wire::{self, Request, sha256};
#[cfg(not(verus_keep_ghost))]
use crate::{evidence, verified_certificate};
#[cfg(not(verus_keep_ghost))]
use serde_json::{Value, json as value};
#[cfg(not(verus_keep_ghost))]
use std::{collections::BTreeSet, fs, path::Path};
#[cfg(not(verus_keep_ghost))]
// verus-boundary 86f349e436d3e4fa8c589cdf0ca601f6ebfbab15c44b75bdfc61a4e602bcb2d5 Resolve the configured state_path via the runner checked-path service.
fn location(req: &Request, r: &Registry) -> Result<std::path::PathBuf, String> {
    let path = r.workflow["integration"]["evidence"]
        .as_str()
        .ok_or("E_INTEGRATION_BINDING: evidence path")?;
    if !state_path(path) {
        return Err("E_INTEGRATION_BINDING: evidence must be in state".into());
    }
    req.artifact(value!({"operation":"checked-path","path":path}))
}
#[cfg(not(verus_keep_ghost))]
// verus-boundary 9b1c61775f4a3664c239397798d828a7c4475870f16afb56e7e7eb29ff74fda7 Collect the declared JSON keys and their cardinality for admit_binding.
pub fn validate_bind(r: &Registry) -> Result<(), String> {
    let keys = r.workflow["integration"]["bind"].as_array().unwrap();
    let supplied: BTreeSet<_> = keys.iter().filter_map(Value::as_str).collect();
    let fields = verified_certificate::binding_fields();
    let admitted = verified_certificate::admit_binding(
        keys.len() == fields.len() + 1,
        supplied == fields.into_iter().chain(["results_digest"]).collect(),
    );
    if !admitted {
        return Err(
            "E_INTEGRATION_BINDING: all specified evidence fields must be bound exactly once"
                .into(),
        );
    }
    Ok(())
}
#[cfg(not(verus_keep_ghost))]
// verus-boundary b55ff81d018c292359229e103f64a77a98674148cb267dfd6639a77c20fac779 Adapt producer fields, canonical serialization and native state path writes to publish.
pub fn produce(
    req: &Request,
    r: &Registry,
    ctx: &Value,
    mut binding: Value,
    plan: &Execution,
    results: &ProjectEvidence,
    effective: &Value,
) -> Result<Value, String> {
    let report = req.observations["report_path"]
        .as_str()
        .filter(|p| state_path(p))
        .ok_or("E_WORKFLOW_EVIDENCE: retained runner report path missing")?;
    binding["schema_version"] = 1.into();
    binding["status"] = "passed".into();
    binding["results_digest"] = wire::digest(&results.wire)?.into();
    for k in producer_fields() {
        binding[k] = ctx[k].clone();
    }
    binding["producer"] = value!({"judge":req.judge_id,"request_id":req.request_id,"candidate":req.candidate.commit,"root":req.candidate.root,"report_path":report,"context_digest":req.context.sha256});
    if let Some(directory) =
        req.observations["preparation"]["request"]["native_artifacts"]["directory"].as_str()
    {
        binding["producer"]["artifact_directory"] = value!(directory);
    }
    binding["proof"] = value!({"context":ctx,"plan":plan,"results":results.wire,"effective_inputs":effective,"judges":req.observations["judges"]});
    let path = location(req, r)?;
    let ready = path.parent().map_or(Ok(()), |parent| {
        fs::create_dir_all(parent).map_err(|e| e.to_string())
    });
    let bytes = verified_certificate::publish(
        ready,
        || wire::canonical(&binding),
        |bytes| fs::write(path, bytes).map_err(|e| e.to_string()),
    )?;
    Ok(
        value!({"sha256":sha256(&bytes),"path":r.workflow["integration"]["evidence"],"producer_report":report,"validation_scope":"declared inputs; complete runtime closure remains a separate obligation"}),
    )
}
#[cfg(not(verus_keep_ghost))]
// verus-boundary 9f2ba334586fe691e372e7ecb48402f928b88e4fe1e4591727a5fd91090acd64 Collect JSON fields by key and pass the observed equality to agreed_output.
fn report_output<'a>(report: &'a Value, key: &str) -> Result<&'a Value, String> {
    let values: Vec<_> = report["judges"]
        .as_array()
        .ok_or("missing judges")?
        .iter()
        .filter_map(|j| j["response"]["outputs"].get(key))
        .collect();
    verified_certificate::agreed_output(&values, |_| true, |a, b| values[a] == values[b])
        .ok_or_else(|| format!("missing/conflicting report {key}"))
}

#[cfg(not(verus_keep_ghost))]
// verus-boundary beba5ef7bc9c3516ff5796acfa86f7c3aa2e396d0b2c3277e04126737c4d7418 Compare native JSON pairs through the verified first_mismatch search.
fn matching_values(pairs: &[(&Value, &Value)]) -> bool {
    verified_certificate::first_mismatch(pairs.len(), |i| pairs[i].0 == pairs[i].1).is_none()
}

#[cfg(not(verus_keep_ghost))]
// verus-boundary a5c82e37867a9e203605c1d2ec463b6b0d770427bfa2bf70ef655202d7530a95 Read the retained evidence and invoke the runner, routes and projects queries, adapting their fields to replay_collection and the producer, report, age and integration predicates.
pub fn consume(
    queries: &mut crate::registration::QueryFacts,
    reader: &crate::facts::Reader,
    req: &Request,
    r: &Registry,
    ctx: &Value,
    binding: &Value,
    observation: Option<&Value>,
) -> Result<Value, String> {
    let digest = ctx["integration_evidence"]
        .as_str()
        .ok_or("E_INTEGRATION_REQUIRED: no evidence digest")?;
    let path = location(req, r)?;
    let relative = path
        .strip_prefix(&req.candidate.root)
        .map_err(|e| e.to_string())?
        .to_str()
        .ok_or("certificate path UTF8")?;
    req.artifact::<()>(value!({"operation":"retain-read","path":relative}))?;
    let bytes = fs::read(path).map_err(|e| format!("E_INTEGRATION_REQUIRED: {e}"))?;
    let mut check = || -> Result<Value, String> {
        crate::verified_evidence::bind_digest((), &sha256(&bytes), digest)
            .map_err(|()| "certificate byte digest differs")?;
        let c: Value = req.decode(&bytes)?;
        if !verified_certificate::admit_certificate_header(
            c["schema_version"].as_u64(),
            c["status"].as_str(),
        ) {
            return Err("certificate did not succeed".into());
        }
        let fields = verified_certificate::binding_fields();
        if let Some(index) = verified_certificate::first_mismatch(fields.len(), |i| {
            let field = fields[i];
            c[field] == binding[field]
        }) {
            return Err(format!("different binding {}", fields[index]));
        }
        let proof = &c["proof"];
        let producer = &c["producer"];
        let candidate = producer["candidate"]
            .as_str()
            .ok_or("missing producer candidate")?;
        if !verified_certificate::producer_tree(&reader.verify_oid(candidate)?, &req.candidate.tree)
        {
            return Err("producer candidate tree differs".into());
        }
        let old_ctx = &proof["context"];
        if !verified_certificate::admit_producer_context(
            old_ctx["schema_version"].as_u64(),
            old_ctx["run_kind"].as_str(),
            old_ctx["candidate"].as_str(),
            candidate,
        ) || !matching_values(&[(
            &Value::String(wire::digest(old_ctx)?),
            &producer["context_digest"],
        )]) {
            return Err("producer context differs".into());
        }
        let fields = producer_fields();
        if let Some(index) = verified_certificate::first_mismatch(fields.len(), |i| {
            let field = fields[i];
            c[field] == old_ctx[field]
        }) {
            return Err(format!("producer {} differs", fields[index]));
        }
        // Evidence must still be fresh at this observation, not only at its original run.
        let timestamp = |v: &Value| {
            time::OffsetDateTime::parse(
                v["observed_at"].as_str().unwrap_or(""),
                &time::format_description::well_known::Rfc3339,
            )
            .map(|timestamp| timestamp.unix_timestamp_nanos())
            .map_err(|e| e.to_string())
        };
        let producer_time = timestamp(old_ctx)?;
        if !crate::verified_branch::current_observation_allowed(timestamp(ctx)?, producer_time) {
            return Err("producer observation is in the future".into());
        }
        let mut now = old_ctx.clone();
        now["observed_at"] = ctx["observed_at"].clone();
        let plan: Execution =
            serde_json::from_value(proof["plan"].clone()).map_err(|e| e.to_string())?;
        let results = projects::read(req, r, &proof["results"])?;
        evidence::execution(req, r, &plan, &results)?;
        if !matching_values(&[(
            &c["results_digest"],
            &Value::String(wire::digest(&results.wire)?),
        )]) || plan.root != Path::new(producer["root"].as_str().ok_or("producer root")?)
            || !matching_values(&[
                (&plan.binding["candidate"], &value!(candidate)),
                (&plan.binding["base"], &value!(req.base.commit)),
                (&plan.binding["registry"], &value!(req.registries.digest)),
                (&plan.binding["context"], &producer["context_digest"]),
            ])
        {
            return Err("producer plan/results binding differs".into());
        }
        let retained_inputs = evidence::inputs(
            &proof["effective_inputs"],
            &req.base.commit,
            candidate,
            &req.candidate.tree,
            &plan.root,
        )?;
        if !matching_values(&[(&retained_inputs, &c["effective_inputs"])]) {
            return Err("retained effective inputs differ".into());
        }
        let report_path = producer["report_path"]
            .as_str()
            .filter(|p| state_path(p))
            .ok_or("retained report path")?;
        let physical:String=req.artifact(value!({"operation":"resolve-original","original":{"path":report_path,"sha256":""},"transport":null}))?;
        let report_file: std::path::PathBuf =
            req.artifact(value!({"operation":"checked-path","path":physical}))?;
        let collection_limit = || {
            r.config["execution_units"]["collection_limits"]["report_bytes"]
                .as_u64()
                .ok_or("collected producer report bound")
        };
        if results.results.completion.is_some() {
            let bytes = fs::metadata(&report_file).map_err(|e| e.to_string())?.len();
            if !verified_certificate::report_fits(bytes, collection_limit()?) {
                return Err("collected producer report exceeds registered bound".into());
            }
        }
        req.artifact::<()>(value!({"operation":"retain-read","path":physical}))?;
        let report_bytes = fs::read(&report_file)
            .map_err(|e| format!("producer report absent/not finalized: {e}"))?;
        let report: Value = req.decode(&report_bytes)?;
        if results.results.completion.is_some() {
            let bytes: u64 = req.evidence(value!({
                "operation":"report-transport-bytes","report":report,"metadata_bytes":report_bytes.len()
            }))?;
            if !verified_certificate::report_fits(bytes, collection_limit()?) {
                return Err(
                    "collected producer metadata and original streams exceed registered bound"
                        .into(),
                );
            }
        }
        use verified_certificate::Encoding;
        let marker = report.get("report_encoding");
        let report = match verified_certificate::report_encoding(
            marker.is_some(),
            marker.and_then(Value::as_str),
        ) {
            Encoding::Plain => report,
            Encoding::Scoped => {
                req.evidence(value!({"operation":"expand-scoped-report","report":report}))?
            }
            Encoding::Unsupported => return Err("unsupported producer report encoding".into()),
        };
        if !verified_certificate::admit_report_status(report["status"].as_str())
            || !matching_values(&[
                (&report["report_path"], &value!(report_path)),
                (&report["base"], &value!(req.base.commit)),
                (&report["candidate"], &value!(candidate)),
                (&report["candidate_tree"], &value!(req.candidate.tree)),
                (&report["registry_digest"], &value!(req.registries.digest)),
                (&report["context_digest"], &producer["context_digest"]),
            ])
        {
            return Err("producer runner did not finalize a matching successful report".into());
        }
        let expected = [
            &proof["plan"],
            &proof["results"],
            &proof["effective_inputs"],
        ];
        for (key, expected) in verified_certificate::report_outputs()
            .into_iter()
            .zip(expected)
        {
            if !matching_values(&[(report_output(&report, key)?, expected)]) {
                return Err("producer report outputs differ".into());
            }
        }
        let expanded = report["judges"]
            .as_array()
            .ok_or("producer judges")?
            .iter()
            .map(|record| {
                req.evidence::<Value>(value!({"operation":"expand-record","record":record}))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let records = &expanded;
        if results.results.completion.is_some() {
            let original: Request =
                serde_json::from_value(report["request"].clone()).map_err(|e| e.to_string())?;
            req.evidence::<()>(value!({"operation":"validate-request","request":original}))?;
            if original.candidate.root != plan.root
                || !matching_values(&[(
                    &value!(original.context.sha256),
                    &producer["context_digest"],
                )])
            {
                return Err("collected producer request differs".into());
            }
            let parsed: Value = req.evidence(value!({
                "operation": "retained-judges",
                "request": original,
                "bindings": r.judges["judges"],
                "records": report["judges"],
                "judge": producer["judge"]
            }))?;
            let findings: Vec<Value> = records
                .iter()
                .flat_map(|row| {
                    row["response"]["findings"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .cloned()
                })
                .collect();
            if !matching_values(&[
                (&report["status"], &parsed["status"]),
                (&report["findings"], &value!(findings)),
            ]) {
                return Err("collected producer summary differs from actual judges".into());
            }
            let original: Request =
                serde_json::from_value(parsed["request"].clone()).map_err(|e| e.to_string())?;
            if !matching_values(&[
                (&value!(original.request_id), &producer["request_id"]),
                (&original.impact, &req.impact),
            ]) || !matching_values(&[(
                &plan.binding,
                &routes::context(
                    req,
                    r,
                    &original,
                    &proof["effective_inputs"],
                    &Default::default(),
                )?
                .binding,
            )]) {
                return Err("collected producer stdin/global obligation binding differs".into());
            }
            let current_plan: Execution =
                serde_json::from_value(evidence::output(req, "execution_plan")?.clone())
                    .map_err(|e| e.to_string())?;
            let expected = routes::collection(req, r, &plan, &current_plan)?;
            verified_certificate::replay_collection(
                matching_values(&[(&expected, &proof["plan"])]),
                |replay| queries.read(req, reader, replay),
                || {
                    projects::check_collection(
                        req,
                        r,
                        &proof["effective_inputs"],
                        &plan,
                        &results,
                        Some(value!({"request":original,"artifacts":report["artifacts"]})),
                    )
                },
            )?;
        }
        let observations = proof["judges"].as_array().ok_or("producer observations")?;
        if !verified_certificate::judge_count_matches(records.len(), observations.len()) {
            return Err("producer judge set differs".into());
        }
        for old in observations {
            let expanded: Value =
                req.evidence(value!({"operation":"expand-record","record":old}))?;
            let old = &expanded;
            let index = verified_certificate::unique_record(records.len(), |i| {
                records[i]["id"] == old["id"]
            })
            .ok_or("producer judge observation missing/duplicate")?;
            let fields: Vec<_> = old
                .as_object()
                .ok_or("producer observation")?
                .iter()
                .collect();
            if verified_certificate::first_mismatch(fields.len(), |i| {
                let (key, original) = fields[i];
                &records[index][key] == original
            })
            .is_some()
            {
                return Err("producer observation changed".into());
            }
        }
        let mut seen = BTreeSet::new();
        let mut executable_map = serde_json::Map::new();
        let runner = &report["executables"][0];
        let rp = runner["path"].as_str().ok_or("runner path")?;
        executable_map.insert(
            "runner".into(),
            value!({"path":evidence::relative(&plan.root,Path::new(rp)),"sha256":runner["sha256"]}),
        );
        for row in records {
            let (response, p) = evidence::record(req, row)?;
            if !seen.insert(response.judge_id.clone()) {
                return Err("duplicate observed judge".into());
            }
            executable_map.insert(
                format!("judge:{}", response.judge_id),
                value!({"path":evidence::relative(&plan.root,&p.executable),"sha256":p.sha256}),
            );
        }
        if !matching_values(&[(&Value::Object(executable_map), &c["executables"])]) {
            return Err("producer executable observations differ".into());
        }
        let index = verified_certificate::unique_record(records.len(), |i| {
            records[i]["id"] == producer["judge"]
        })
        .ok_or("producer workflow result differs")?;
        let own = &records[index];
        let workflow = &own["response"]["outputs"]["workflow"];
        if !verified_certificate::producer_claim(
            own["request_id"] == producer["request_id"],
            workflow["mode"].as_str(),
            workflow["integration"]["sha256"].as_str(),
            digest,
        ) {
            return Err("producer workflow result differs".into());
        }
        // The sealed producer record attests its original native round. Reuse its
        // classification only after validating the producer request, process and output.
        let round = crate::branch::NativeRound::from_producer(&workflow["branch"], old_ctx)?;
        if let Some(observation) = observation {
            round.current_age(old_ctx, &r.workflow, observation)?;
        }
        let branch = crate::branch::with_reader(reader, candidate, &now, &r.workflow, &round)?;
        if !verified_certificate::integration_branch(branch["kind"].as_str()) {
            return Err("producer is not integration".into());
        }
        Ok(
            value!({"sha256":digest,"producer_report":report_path,"producer_report_sha256":sha256(&report_bytes),"producer_candidate":candidate,"consumer_candidate":req.candidate.commit,"candidate_tree":req.candidate.tree,"commit_metadata_mapped":candidate!=req.candidate.commit}),
        )
    };
    check().map_err(|e| format!("E_INTEGRATION_MISMATCH: {e}"))
}
