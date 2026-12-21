#![allow(unexpected_cfgs)]
#![cfg(not(verus_keep_ghost))]

use serde_json::{Value, json};
use std::{
    env,
    io::{self, BufRead, Write},
    process,
};

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let case = env::var("CASE").unwrap();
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
        let mut header = String::new();
        input.read_line(&mut header).unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&header).unwrap(),
            json!({"program":"registration-fixture","args":["workflow-views-v1"],"env":{"KEY":"value"},
                "timeout_seconds":10,"output_limit_bytes":65536})
        );
        let request: Value = serde_json::from_reader(input).unwrap();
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
