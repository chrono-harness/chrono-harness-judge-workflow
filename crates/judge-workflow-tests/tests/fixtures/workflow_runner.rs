#![allow(unexpected_cfgs)]
#![cfg(not(verus_keep_ghost))]

use serde_json::{Value, json};
use std::{
    env,
    io::{self, BufRead, Write},
    process,
};

fn query_frame(input: &mut impl BufRead) -> (Value, Value) {
    let mut line = String::new();
    input.read_line(&mut line).unwrap();
    let mut header: Value = serde_json::from_str(&line).unwrap();
    let env = header["env"].as_object_mut().unwrap();
    let offer = env.remove(chrono_bulk::ENV).unwrap();
    let peer = chrono_bulk::Receiver::parse(
        header["args"][0].as_str().unwrap(),
        offer.as_str().unwrap(),
        65536,
        65536,
    )
    .unwrap();
    let bytes = peer.read(input).unwrap();
    (header, serde_json::from_slice(&bytes).unwrap())
}

fn main() {
    assert!(env::var_os(chrono_bulk::ENV).is_none());
    if env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("judge-command-v1")) {
        use std::{io::Read, os::unix::ffi::OsStrExt};
        let args: Vec<_> = env::args_os().skip(1).collect();
        assert_eq!(args.len(), 9);
        assert_eq!(args[1], "chrono-judge-workflow");
        assert_eq!(args[2], env::var_os("EXPECTED_VERSION").unwrap());
        assert_eq!(args[3], env::var_os("EXPECTED_CLI").unwrap());
        assert_eq!(args[4], "evaluate-workflow-v1");
        assert_eq!(args[5], "E_WORKFLOW_INPUT");
        assert_eq!(args[6], "--admission-result");
        assert_eq!(args[7], "--opaque");
        assert_eq!(args[8].as_bytes(), b"arg\xff");
        let mut bytes = vec![];
        io::stdin().read_to_end(&mut bytes).unwrap();
        assert_eq!(bytes, b"request");
        io::stdout().write_all(b"response").unwrap();
        eprintln!("delegated diagnostic");
        process::exit(7);
    }
    let args: Vec<_> = env::args().skip(1).collect();
    let case = env::var("CASE").unwrap();
    if env::var_os("DELIVERY").is_some() {
        return delivery(&args[0], &case);
    }
    let mut input = io::stdin().lock();
    let mut registration = json!({"request_id":"w","commits":["old","new"],
        "git_facts":{"binding":"pair","processes":["registry-a","registry-b"]},
        "error":"E_REGISTRY: rejected"});
    match case.as_str() {
        "foreign" => registration["commits"] = json!(["old", "other"]),
        "header" => registration["git_facts"]["binding"] = json!("other"),
        "array" => registration["git_facts"]["processes"] = Value::Null,
        "error" => registration["error"] = json!(17),
        "accepted" => {
            registration = json!({"request_id":"w","commits":["old","new"],"git_facts":registration["git_facts"],
            "config":{},"projects":{},"filemap":{},"judges":{},"workflow":{},"methods":{"Ok":{}},
            "test_operations":{},"effective_inputs":{"Ok":{}},"conversion":{}})
        }
        _ => {}
    }
    let [operation] = args.as_slice() else {
        panic!("{args:?}")
    };
    if operation == "run-command-v1" {
        let (header, request) = query_frame(&mut input);
        assert_eq!(
            header,
            json!({"program":"registration-fixture","args":["workflow-views-v1"],"env":{"KEY":"value"},
                "timeout_seconds":10,"output_limit_bytes":65536})
        );
        assert_eq!(request["request"]["request_id"], "w");
        assert_eq!(request["replay"], false);
        assert_eq!(
            request["originals"],
            json!([{"config":"base"},{"config":"candidate"}])
        );
        let report = registration.to_string();
        println!(
            "{}",
            json!({"exit_code":0,"stdout_length":report.len(),"stderr_length":0})
        );
        print!("{report}");
        return;
    }
    let mut observations = 0;
    let mut decoded = 0;
    for line in input.lines() {
        let q: Value = serde_json::from_str(&line.unwrap()).unwrap();
        let result = match operation.as_str() {
            "git-facts-v1" if q["mode"] == "request" => {
                assert_eq!(
                    q["request"]["candidate"]["root"],
                    json!(env::current_dir().unwrap())
                );
                json!({"bound":true})
            }
            "git-facts-v1" if q["op"] == "registry-snapshot" => json!({
                "effective_path":"config","originals":{"config":q["endpoint"]},
                "values":{"config":{"registries":{"judges":"judges"},"tools":[
                    {"id":"chrono-judge-registration","program":"registration-fixture"}],
                    "protocol":{"timeout_seconds":10,"stdout_limit_bytes":65536}},
                    "judges":{"judges":[{"id":"registration","executable":"must-not-run"}]}}
            }),
            "git-facts-v1" if q["op"] == "observation" => {
                observations += 1;
                let rows = match (observations, case.as_str()) {
                    (1, "foreign") => json!(["unbound"]),
                    (1, "local") => Value::Null,
                    (1, _) => json!(["before"]),
                    (2, "shrank") => json!([]),
                    (2, _) => json!(["before", "after"]),
                    _ => panic!("unexpected extra observation"),
                };
                json!({"binding":"pair","processes":rows})
            }
            "judge-evidence-v1" if q["operation"] == "decode-json" => {
                decoded += 1;
                let value: Value = serde_json::from_str(q["text"].as_str().unwrap()).unwrap();
                if decoded == 1 {
                    assert_eq!(value, registration);
                } else {
                    assert_eq!(value, json!({"schema_version":1}));
                }
                value
            }
            _ => panic!("{operation} {q}"),
        };
        println!("{}", json!({"Ok":result}));
        io::stdout().flush().unwrap();
    }
    if case == "close" {
        process::exit(if operation == "git-facts-v1" { 4 } else { 5 });
    }
}

// The workflow executable owns the verdict and certificate. This process
// supplies only the facts returned at the three session and command boundaries.
fn delivery(operation: &str, case: &str) {
    let fixture: Value = serde_json::from_slice(&std::fs::read("fixture").unwrap()).unwrap();
    let request = &fixture["request"];
    let view = &fixture["view"];
    let root = env::current_dir().unwrap();
    assert_eq!(request["candidate"]["root"], json!(root));
    let mut input = io::stdin().lock();
    if operation == "run-command-v1" {
        let (header, q) = query_frame(&mut input);
        let command = header["args"][0].as_str().unwrap();
        let program = match command {
            "workflow-views-v1" => "registration",
            "read-results-v1" | "check-collection-v1" => "projects",
            _ => "routes",
        };
        assert_eq!(
            header,
            json!({"program":program,"args":[command],"env":{"KEY":"value"},
            "timeout_seconds":10,"output_limit_bytes":65536})
        );
        let original = &fixture["producer"];
        let retained = &original["prior_results"][0]["outputs"];
        let current = &request["prior_results"][0]["outputs"];
        let mut label = command;
        let mut exit = 0;
        let bytes = match command {
            "workflow-views-v1" => {
                let replay = q["replay"].as_bool().unwrap();
                assert_eq!(
                    q,
                    json!({"request":request,"originals":[{"config":"base"},{"config":"candidate"}],"replay":replay})
                );
                let mut result = view.clone();
                if replay {
                    label = "replay";
                    result["git_facts"]["processes"] = json!(["replayed"]);
                    result["replayed"] = json!(case != "reject-replay");
                }
                result.to_string()
            }
            "read-results-v1" => {
                assert!(q == current["tests"] || q == retained["tests"]);
                json!({"passed":true,"results":q}).to_string()
            }
            "check-plan-receipts-v1" => {
                let plan = &q["plan"];
                assert!(plan == &current["execution_plan"] || plan == &retained["execution_plan"]);
                let receipts = if let Some(row) = current["tests"]["executed"].get(0) {
                    json!({"verify":row["receipt"]})
                } else {
                    json!({})
                };
                assert_eq!(q["receipts"], receipts);
                json!({"plan":plan["identity"],"operations":{"verify":null}}).to_string()
            }
            "plan-context-v1" => {
                let old = q["request"] != *request;
                let outputs = if old {
                    assert_eq!(q["request"], *original);
                    retained
                } else {
                    current
                };
                assert_eq!(q["effective_inputs"], outputs["effective_inputs"]);
                let mut expanded = if old {
                    assert_eq!(q["templates"], json!({}));
                    json!({})
                } else {
                    assert_eq!(q["templates"], json!({"verify":["{root}"]}));
                    json!({"verify":[root]})
                };
                if old {
                    label = "producer-context";
                    if case == "extra-key" {
                        expanded["extra"] = json!([]);
                    }
                }
                json!({"request_id":q["request"]["request_id"],"binding":outputs["execution_plan"]["binding"],"expanded":expanded}).to_string()
            }
            "collection-plan-v1" => {
                assert_eq!(
                    q,
                    json!({"root":root,"binding":retained["execution_plan"]["binding"],"selected":["test:a","test:b"],
                    "filemap":view["filemap"],"projects":view["projects"],"test_operations":view["test_operations"],
                    "environment":current["execution_plan"]["environment"]})
                );
                let mut plan = retained["execution_plan"].clone();
                if case == "plan" {
                    plan["identity"] = json!("substituted");
                }
                plan.to_string()
            }
            "check-collection-v1" => {
                assert_eq!(q["request"], *request);
                let outputs = if q["retained"].is_null() {
                    assert!(q.get("retained").is_some());
                    current
                } else {
                    label = "check-retained";
                    assert_eq!(
                        q["retained"],
                        json!({"request":original,"artifacts":{"unit":"original"}})
                    );
                    retained
                };
                assert_eq!(q["effective_inputs"], outputs["effective_inputs"]);
                assert_eq!(q["plan"], outputs["execution_plan"]);
                assert_eq!(q["results"], outputs["tests"]);
                match (label, case) {
                    ("check-retained", "nonempty") => "extra".to_string(),
                    ("check-retained", "refusal") => {
                        exit = 3;
                        "retained rejected\n".to_string()
                    }
                    _ => String::new(),
                }
            }
            _ => panic!("{command}"),
        };
        let mut trace = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open("queries")
            .unwrap();
        writeln!(trace, "{label}").unwrap();
        println!(
            "{}",
            json!({"exit_code":exit,"stdout_length":if exit==0 {bytes.len()}else{0},
            "stderr_length":if exit==0 {0}else{bytes.len()}})
        );
        print!("{bytes}");
        return;
    }
    let mut observations = Vec::new();
    let mut originals = 0;
    let trace = |label: &str| {
        let mut log = std::fs::OpenOptions::new()
            .append(true)
            .open("queries")
            .unwrap();
        writeln!(log, "{label}").unwrap();
    };
    for line in input.lines() {
        let q: Value = serde_json::from_str(&line.unwrap()).unwrap();
        let result = match operation {
            "git-facts-v1" => match q["op"].as_str() {
                None => {
                    if case == "history" {
                        assert_eq!(q, json!({"mode":"history"}));
                        trace("history");
                    } else {
                        assert_eq!(q, json!({"mode":"request","request":request}));
                    }
                    json!({"bound":true})
                }
                Some("verify-commit") => {
                    if q["commit"] == "old" {
                        json!("bt")
                    } else {
                        json!("ct")
                    }
                }
                Some("check-branch-name") => Value::Null,
                Some("shallow-boundaries") => json!([]),
                Some("parents") => {
                    assert_eq!(q, json!({"op":"parents","commit":"merge"}));
                    trace("parents");
                    if case == "parent-error" {
                        println!("{}", json!({"Err":"parent lookup failed"}));
                        io::stdout().flush().unwrap();
                        continue;
                    }
                    fixture["parents"].clone()
                }
                Some("reachable-difference-count") => {
                    if case == "branch-lag" && q["include"] == "old" && q["exclude"] == "fork" {
                        trace("old:fork");
                        println!("{}", json!({"Ok":4}));
                        io::stdout().flush().unwrap();
                        continue;
                    }
                    if case == "history" || fixture.get("parents").is_some() {
                        trace(&format!(
                            "{}:{}",
                            q["include"].as_str().unwrap(),
                            q["exclude"].as_str().unwrap()
                        ));
                    }
                    json!(0)
                }
                Some("registry-snapshot") => {
                    let mut snapshot = json!({"effective_path":"config","originals":{"config":q["endpoint"]},
                    "values":{"config":view["config"],"judges":view["judges"],"projects":view["projects"],
                    "filemap":view["filemap"],"workflow":view["workflow"]}});
                    if let Some(versions) = fixture.get("versions") {
                        let endpoint = q["endpoint"].as_str().unwrap();
                        trace(endpoint);
                        for (name, version) in versions[endpoint].as_object().unwrap() {
                            snapshot["values"][name]["schema_version"] = version.clone();
                        }
                    }
                    snapshot
                }
                Some("observation") => {
                    observations.push(observations.len());
                    json!({"binding":"pair","processes":observations})
                }
                _ => panic!("{q}"),
            },
            "retained-artifacts-v1" => {
                let op = q["operation"].as_str().unwrap();
                if op == "read-original" {
                    let (label, reference) = match originals {
                        0 => ("report", "report_ref"),
                        1 => ("payload", "payload_ref"),
                        _ => panic!("unexpected additional original"),
                    };
                    assert_eq!(q["original"], fixture[reference]);
                    originals += 1;
                    trace(label);
                    if case == format!("missing-{label}") {
                        println!("{}", json!({"Err":format!("missing {label}")}));
                        io::stdout().flush().unwrap();
                        continue;
                    }
                    json!(fixture[label].to_string())
                } else if op == "resolve-original" {
                    assert_eq!(q["original"]["path"], ".chrono-harness/state/report");
                    json!(".chrono-harness/state/report")
                } else {
                    let path = q["path"].as_str().unwrap();
                    assert!(matches!(
                        path,
                        ".chrono-harness/state/report" | ".chrono-harness/state/certificate"
                    ));
                    match op {
                        "checked-path" => json!(root.join(path)),
                        "retain-read" => Value::Null,
                        _ => panic!("{q}"),
                    }
                }
            }
            "judge-evidence-v1" => match q["operation"].as_str().unwrap() {
                "decode-json" => serde_json::from_str(q["text"].as_str().unwrap()).unwrap(),
                "observe-record" => json!({"record":q["record"],"stdout_matches":true}),
                "check-process" => {
                    let outputs = &request["prior_results"][0]["outputs"];
                    let checked = if q["process"] == view["conversion"]["process"] {
                        trace("conversion");
                        "conversion"
                    } else if q["process"] == outputs["tests"]["executed"][0]["receipt"]["process"]
                    {
                        "receipt"
                    } else {
                        assert_eq!(
                            q["process"],
                            outputs["execution_plan"]["tools"]["compiler"]["version"]
                        );
                        "tool"
                    };
                    let mut log = std::fs::OpenOptions::new()
                        .create(true)
                        .append(true)
                        .open("processes")
                        .unwrap();
                    writeln!(log, "{checked}").unwrap();
                    Value::Null
                }
                "required-units" => {
                    assert_eq!(q["units"], json!({"left":["test:a"],"right":["test:b"]}));
                    trace("required-units");
                    if case == "fallback" {
                        assert_eq!(q["selected"], json!(["test:a"]));
                        json!(["left"])
                    } else {
                        assert_eq!(q["selected"], json!(["test:a", "test:b"]));
                        if case == "unit-error" {
                            println!("{}", json!({"Err":"missing registered test"}));
                            io::stdout().flush().unwrap();
                            continue;
                        }
                        json!(["left", "right"])
                    }
                }
                "expand-scoped-report" => {
                    trace("expand");
                    assert_eq!(q["report"], fixture["metadata"]);
                    if case == "expand-error" {
                        println!("{}", json!({"Err":"missing original stream"}));
                        io::stdout().flush().unwrap();
                        continue;
                    }
                    fixture["expanded"].clone()
                }
                "report-transport-bytes" => {
                    if let Some(metadata) = fixture.get("metadata") {
                        assert_eq!(q["report"], *metadata);
                        assert_eq!(q["metadata_bytes"], metadata.to_string().len());
                        trace("transport");
                    }
                    if case == "oversize" {
                        json!(65537)
                    } else if fixture.get("metadata").is_some() {
                        json!(65536)
                    } else {
                        q["metadata_bytes"].clone()
                    }
                }
                "expand-record" => q["record"].clone(),
                "validate-request" => {
                    assert_eq!(q["request"], fixture["producer"]);
                    Value::Null
                }
                "retained-judges" => {
                    assert_eq!(q["request"], fixture["producer"]);
                    assert_eq!(q["bindings"], view["judges"]["judges"]);
                    assert_eq!(q["judge"], "workflow");
                    assert_eq!(q["records"].as_array().unwrap().len(), 2);
                    json!({"status":"pass","request":fixture["producer"]})
                }
                _ => panic!("{q}"),
            },
            _ => panic!("{operation}"),
        };
        println!("{}", json!({"Ok":result}));
        io::stdout().flush().unwrap();
    }
}
