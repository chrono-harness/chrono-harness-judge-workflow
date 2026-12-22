//! Deployment checks for the files selected by this host.
#![allow(unexpected_cfgs)]
#[cfg(not(verus_keep_ghost))]
use vstd::prelude::verus;
#[cfg(verus_keep_ghost)]
use vstd::prelude::*;

#[path = "setup_retention.rs"]
mod setup_retention;

verus! {
fn retention_cases() -> (passed: bool)
    ensures passed,
{
    use setup_retention::{PolicyAction, policy_action, publication_accepted, exit_code};
    let missing = policy_action(None);
    let present = policy_action(Some(true));
    let other = policy_action(Some(false));
    matches!(missing, PolicyAction::Initialize)
        && matches!(present, PolicyAction::Preserve)
        && matches!(other, PolicyAction::Reject)
        && publication_accepted(true, None)
        && publication_accepted(false, Some(present))
        && !publication_accepted(false, Some(other))
        && !publication_accepted(false, Some(missing))
        && !publication_accepted(false, None)
        && exit_code(true) == 0 && exit_code(false) == 1
}

pub fn setup_keys(tool: bool, requested: bool, extra: bool) -> (accepted: bool)
    ensures accepted == (tool == requested && !extra),
{
    tool == requested && !extra
}

/// Initialize retention before scheduling the first maintenance round.
pub fn setup_sequence(commands: &[String], instructions: bool) -> (accepted: bool)
    ensures accepted == (commands.len() == (if instructions { 4usize } else { 3usize })
        && commands@[0]@ == "sh .chrono-harness/install-tools.sh"@
        && (!instructions || commands@[1]@ == "mise exec -- chrono-instructions sync-rules --host-root ."@)
        && commands@[commands@.len() - 2]@ == "sh .chrono-harness/setup-check-retention.sh"@
        && commands@[commands@.len() - 1]@ == "sh .chrono-harness/setup-maintenance.sh"@),
{
    if commands.len() != (if instructions { 4usize } else { 3usize }) { return false; }
    commands[0] == "sh .chrono-harness/install-tools.sh".to_string() && (!instructions
        || commands[1] == "mise exec -- chrono-instructions sync-rules --host-root .".to_string())
        && commands[commands.len() - 2] == "sh .chrono-harness/setup-check-retention.sh".to_string()
        && commands[commands.len() - 1] == "sh .chrono-harness/setup-maintenance.sh".to_string()
}

// verus-boundary 54fad5ff61ca938f8df0967824c2fef771bb2b0a26dfe7ba2eb1f6944c2dfbea Load the maintenance shell source with include_str for maintenance_digest_matches.
pub fn deployed_maintenance() -> (source: &'static str) {
    include_str!("../setup-maintenance.sh")
}

pub fn maintenance_digest_matches(digest: &String) -> (accepted: bool)
    ensures accepted == (digest@ == "9f9266980667e120b253d2a2c1328ea5d6344d5c654d3d071902adb49255141d"@),
{
    *digest == "9f9266980667e120b253d2a2c1328ea5d6344d5c654d3d071902adb49255141d".to_string()
}

// verus-boundary 05fe412fbcdbbe79d81be16deb0e26fb0087e35f170038add9a4cca94b68c04b Embed the host mise manifest for the native TOML setup checks.
pub fn mise_manifest() -> (s: &'static str) {
    include_str!("../../.config/mise/conf.d/chrono-harness.toml")
}

/// The template renders these same rows into both mise platform tables.
pub fn installed_asset(linux: bool) -> (fields: (&'static str, usize))
    ensures linux ==> fields.0@ == "linux-x86_64"@ && fields.1 == 1,
        !linux ==> fields.0@ == "macos-aarch64"@ && fields.1 == 2,
{
    if linux {
        ("linux-x86_64", 1)
    } else {
        ("macos-aarch64", 2)
    }
}

/// mise reports file/key presence and applies the selected Rust-regex expression.
#[derive(Clone, Copy)]
pub enum InstalledValue { Pin, Use, Reject }

pub fn installed_value(present: bool, matches: bool) -> (action: InstalledValue)
    ensures !present ==> action == InstalledValue::Pin,
        present && matches ==> action == InstalledValue::Use,
        present && !matches ==> action == InstalledValue::Reject,
{
    if !present { InstalledValue::Pin } else if matches { InstalledValue::Use }
    else { InstalledValue::Reject }
}

pub fn installed_pattern(is_version: bool) -> (pattern: &'static str)
    ensures is_version ==> pattern@ == "^[0-9]+[.][0-9]+[.][0-9]+(-[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*)?$"@,
        !is_version ==> pattern@ == "^sha256:[a-f0-9]{64}$"@,
{
    if is_version { "^[0-9]+[.][0-9]+[.][0-9]+(-[A-Za-z0-9-]+([.][A-Za-z0-9-]+)*)?$" } else { "^sha256:[a-f0-9]{64}$" }
}

// verus-boundary 6c5658f3982b6dc6a0fbcd5259d6dcecf07be5db0a452de1b4b5fda96380f46a Embed the installed selector TOML consumed by the platform and asset tests.
pub fn installed_config() -> (s: &'static str) {
    include_str!("../../.config/mise/conf.d/selected-chrono-harness.toml")
}

/// Bind the running host adapter to this existing Verus operation.
// verus-boundary 95a66f37f8ca5dd9ab5dd335aad9e7c5fc03d026a5fdd6e4aa965259b3cb8531 Read both launchers and the component-check JSON for the native deployment test.
pub fn native_compiler_check() -> (&'static str, &'static str, &'static str) {
    (include_str!("../../check.sh"),
     include_str!("../native-check.sh"),
     include_str!("native-check.json"))
}

/// The deployed CI bootstrap is an input to the host checks.
// verus-boundary a3bf451b7a7bab959bda7eb2389027f3c2092cea9e7bf1809a945e49ab296402 Read the hosted installer text for the fixed-component deployment test.
pub fn deployed_ci_installer() -> (source: &'static str) {
    include_str!("install.sh")
}

// verus-boundary 27249edcb83e05c3c2b615c93a98616dcd76c10e68a2ef86bae79d1ed59c8fb9 Join the installer and request with the deployed NUL separator for installer_digest_matches.
pub fn deployed_tool_installer() -> (source: &'static str) {
    concat!(include_str!("../install-tools.sh"), "\0", include_str!("../installer/request.json"))
}

pub fn installer_digest_matches(digest: &String) -> (accepted: bool)
    ensures accepted == (digest@ == "e5a469d1a5ae42488b26de34e1a5870ce13a10ad457ebcbd024bec2519d6707d"@),
{
    *digest == "e5a469d1a5ae42488b26de34e1a5870ce13a10ad457ebcbd024bec2519d6707d".to_string()
}

}

#[cfg(not(verus_keep_ghost))]
mod native {
    use super::*;

    #[test]
    fn retention_initializer_distinguishes_absent_files_and_other_entries() {
        assert!(retention_cases());
    }

    #[test]
    fn native_compiler_check_uses_the_installed_selector_before_source_verification() {
        let (entry, inner, declaration) = native_compiler_check();
        assert!(entry.contains("component-check-v1"));
        assert!(inner.contains("component-check-inner-v1"));
        let request: serde_json::Value = serde_json::from_str(declaration).unwrap();
        assert_eq!(request["product"], "crates/judge-workflow/Cargo.toml");
        assert_eq!(request["inner"]["path"], ".chrono-harness/native-check.sh");
        let sources: Vec<_> = request["sources"]
            .as_array()
            .unwrap()
            .iter()
            .map(|source| source.as_str().unwrap())
            .collect();
        assert_eq!(
            sources,
            [
                "src/lib.rs",
                "src/verified_branch.rs",
                "src/verified_certificate.rs",
                "src/verified_evidence.rs",
                "src/verified_execution.rs",
                "src/verified_response.rs",
                "src/verified_transition.rs",
                "src/branch.rs",
                "src/certificate.rs",
                "src/evidence.rs",
                "src/transition.rs",
                "src/registration.rs",
                "src/routes.rs",
                "src/projects.rs",
            ]
        );
    }

    #[test]
    fn hosted_installer_consumes_the_fixed_component_executables() {
        let source = deployed_ci_installer();
        assert!(source.contains(r#"ci-install-component-v1 "$directory/component.json""#));
        let request: serde_json::Value =
            serde_json::from_str(include_str!("component.json")).unwrap();
        let tools = request["tools"].as_array().unwrap();
        for expected in [
            "chrono-ci",
            "chrono-host-bootstrap=CHRONO_CI_HOST_BOOTSTRAP_EXECUTABLE",
        ] {
            assert!(
                tools.iter().any(|tool| tool.as_str() == Some(expected)),
                "{expected}"
            );
        }
        assert_eq!(request["replace_existing_query"], true);
    }

    #[test]
    fn deployed_tool_installer_matches_the_selected_template() {
        use sha2::{Digest, Sha256};
        let timer = Sha256::digest(deployed_maintenance().as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        assert!(
            maintenance_digest_matches(&timer),
            "setup-maintenance.sh differs from the selected template"
        );
        let digest = Sha256::digest(deployed_tool_installer().as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        assert!(
            installer_digest_matches(&digest),
            "the launcher or its request differs from the selected host installation"
        );
    }

    // verus-boundary df040e315020e3bfdfb1077573a195bd1f3f1342c8d8e8921c92f0de2af0aba0 Render a conditional in the native mise expression test.
    fn when_selected(condition: &str, installed: &str, pinned: &str) -> String {
        format!("{{% if {condition} %}}{installed}{{% else %}}{pinned}{{% endif %}}")
    }

    // Reconstruct the actions of the host's actual mise expressions for every
    // outcome of its built-in file, TOML lookup and regex operations.
    // verus-boundary ae7c70fb1ee14ba00c1fd08256884ab052b3124ee7e65a1b97f6efd72bbe9902 Render the test expression from installed_value and installed_pattern using Rust format strings.
    fn installed_field_expression(is_version: bool, command: &str, index: usize) -> String {
        let (value, lookup, field) = if is_version {
            ("version", format!(r#"data["{command}"][0]"#), "version")
        } else {
            (
                "hash",
                format!(r#"read_toml(path=vars.chrono_selection)["{command}"][{index}]"#),
                "checksum",
            )
        };
        let action = |present, matches| match installed_value(present, matches) {
            InstalledValue::Pin if is_version => String::new(),
            InstalledValue::Pin => r#"{{ PLATFORM["checksum"] }}"#.to_owned(),
            InstalledValue::Use => format!("{{{{ {value} }}}}"),
            InstalledValue::Reject => {
                format!(r#"{{{{ throw(message="Invalid installed release {field}") }}}}"#)
            }
        };
        let assign = format!("{{% set {value} = {lookup} %}}");
        let pattern = installed_pattern(is_version);
        let check = format!(r#"{{% if {value} is matching(pat="{pattern}") %}}"#);
        let yes = action(true, true);
        let no = action(true, false);
        let fallback = action(false, false);
        let end = "{% endif %}";
        let otherwise = "{% else %}";
        let inner = format!("{assign}{check}{yes}{otherwise}{no}{end}");
        if is_version {
            let file = "{% if vars.chrono_selection is exists %}{% set data = read_toml(path=vars.chrono_selection) %}{% endif %}";
            let has = format!(r#"{{% if data is defined and "{command}" in data %}}"#);
            format!("{file}{has}{inner}{end}{fallback}")
        } else {
            when_selected("SELECTED", &inner, &fallback)
        }
    }

    #[test]
    fn installed_assets_use_the_verified_platforms() {
        let answers: serde_yaml::Value =
            serde_yaml::from_str(include_str!("../template-answers.yml")).unwrap();
        let request: serde_json::Value =
            serde_json::from_str(include_str!("../installer/request.json")).unwrap();
        assert_eq!(answers["tool_install_channels"], "stable");
        assert!(answers["tool_versions"].as_mapping().unwrap().is_empty());
        assert_eq!(request["selection"], "receipt");
        let requested = request["tools"].as_array().unwrap();
        let document: toml::Value = toml::from_str(installed_config()).unwrap();
        assert_eq!(
            document["vars"]["chrono_selection"].as_str(),
            Some("{{ config_root }}/.chrono-harness/state/tool-selection/versions.toml")
        );
        assert_eq!(
            document["vars"]["chrono_pins"].as_str(),
            Some("{{ config_root }}/.config/mise/conf.d/chrono-harness.toml")
        );
        let entries = document["tools"].as_table().unwrap();
        assert_eq!(entries.len(), 21);
        assert_eq!(requested.len(), entries.len());
        for (key, tool) in entries {
            let command = key.strip_prefix("http:").unwrap();
            let repository = match command {
                "chrono-cache" => "chrono-harness/chrono-harness-cache",
                "chrono-ci" => "chrono-harness/chrono-harness-ci",
                "chrono-diagnostics" => "chrono-harness/chrono-harness-diagnostics",
                "chrono-distribution" => "chrono-harness/chrono-harness-distribution",
                "chrono-harness" => "chrono-harness/chrono-harness-runner",
                "chrono-host-bootstrap" => "chrono-harness/chrono-harness-host-bootstrap",
                "chrono-host-release" => "chrono-harness/chrono-harness-host-release",
                "chrono-inputs" => "chrono-harness/chrono-harness-inputs",
                "chrono-instructions" => "chrono-harness/chrono-harness-instructions",
                "chrono-judge-ci" => "chrono-harness/chrono-harness-judge-ci",
                "chrono-judge-cost" => "chrono-harness/chrono-harness-judge-cost",
                "chrono-judge-filemap" => "chrono-harness/chrono-harness-judge-filemap",
                "chrono-judge-mixed" => "chrono-harness/chrono-harness-judge-mixed",
                "chrono-judge-projects" => "chrono-harness/chrono-harness-judge-projects",
                "chrono-judge-registration" => "chrono-harness/chrono-harness-judge-registration",
                "chrono-judge-routes" => "chrono-harness/chrono-harness-judge-routes",
                "chrono-judge-workflow" => "chrono-harness/chrono-harness-judge-workflow",
                "chrono-pr" => "chrono-harness/chrono-harness-pr",
                "chrono-test-git" => "chrono-harness/chrono-harness-test-git",
                "chrono-test-git-profile" => "chrono-harness/chrono-harness-test-git",
                "chrono-worktree" => "chrono-harness/chrono-harness-worktree",
                _ => panic!("unexpected selected tool {command}"),
            };
            let row = requested
                .iter()
                .find(|row| row["command"] == command)
                .unwrap_or_else(|| panic!("missing request for {command}"));
            assert_eq!(row["repository"], repository, "{command}");
            assert_eq!(row["selector"], "stable", "{command}");
            let variable = format!("selected_{}", command.replace('-', "_"));
            assert_eq!(
                document["vars"][&variable].as_str(),
                Some(installed_field_expression(true, command, 0).as_str())
            );
            let selected = format!("vars.{variable}");
            let value = format!("{{{{ {selected} }}}}");
            let pin_tool =
                format!(r#"read_toml(path=vars.chrono_pins)["tools"]["http:{command}"]"#);
            let pinned_version = format!(r#"{{{{ {pin_tool}["version"] }}}}"#);
            let version = when_selected(&selected, &value, &pinned_version);
            assert_eq!(tool["version"].as_str(), Some(version.as_str()));
            let platforms = tool["platforms"].as_table().unwrap();
            assert_eq!(platforms.len(), 2);
            for (name, linux) in [("linux-x64", true), ("macos-arm64", false)] {
                let (suffix, index) = installed_asset(linux);
                let pin = format!(r#"{pin_tool}["platforms"]["{name}"]"#);
                let asset = format!(
                    "https://github.com/{repository}/releases/download/v{value}/{command}-{suffix}"
                );
                let pinned_url = format!(r#"{{{{ {pin}["url"] }}}}"#);
                let url = when_selected(&selected, &asset, &pinned_url);
                let checksum = installed_field_expression(false, command, index)
                    .replace("SELECTED", &selected)
                    .replace("PLATFORM", &pin);
                assert_eq!(platforms[name]["url"].as_str(), Some(url.as_str()));
                assert_eq!(
                    platforms[name]["checksum"].as_str(),
                    Some(checksum.as_str())
                );
            }
        }
    }
    // verus-boundary d9605b01e095c6ce0aa9dcef434e85c2325b063ff5ee3f8b8c20229e8465353d Parse mise TOML and project the keys and command list into setup_keys and setup_sequence.
    fn setup_matches(source: &str, instructions: bool) -> bool {
        let Ok(doc) = source.parse::<toml::Table>() else {
            return false;
        };
        let instruction_tool = doc
            .get("tools")
            .and_then(toml::Value::as_table)
            .is_some_and(|tools| tools.contains_key("http:chrono-instructions"));
        let Some(setup) = doc
            .get("tasks")
            .and_then(|tasks| tasks.get("harness-setup"))
            .and_then(toml::Value::as_table)
        else {
            return false;
        };
        if !setup_keys(
            instruction_tool,
            instructions,
            setup.keys().any(|key| key != "run" && key != "description"),
        ) {
            return false;
        }
        let commands: Vec<String> = match setup.get("run") {
            Some(toml::Value::String(one)) => vec![one.clone()],
            Some(toml::Value::Array(steps)) => {
                let Some(all) = steps
                    .iter()
                    .map(|value| value.as_str().map(str::to_owned))
                    .collect::<Option<Vec<_>>>()
                else {
                    return false;
                };
                all
            }
            _ => return false,
        };
        setup_sequence(&commands, instructions)
    }

    #[test]
    fn mise_installs_the_selected_tools_before_refreshing_instructions() {
        let original = mise_manifest();
        let selected = true;
        assert!(setup_matches(original, selected));
        assert!(!setup_matches(
            &original.replace(
                "sh .chrono-harness/install-tools.sh",
                "sh .chrono-harness/install-tools.sh --dry-run"
            ),
            selected
        ));
        assert!(!setup_matches(
            &original.replace(
                "[tasks.harness-setup]",
                "[tasks.harness-setup]\ndepends = ['other']"
            ),
            selected
        ));
        assert!(!setup_matches(
            &original.replace("sh .chrono-harness/setup-check-retention.sh", "true"),
            selected
        ));
        let install_only = "[tools]\n[tasks.harness-setup]\nrun = ['sh .chrono-harness/install-tools.sh', 'sh .chrono-harness/setup-check-retention.sh', 'sh .chrono-harness/setup-maintenance.sh']";
        assert!(setup_matches(install_only, false));
        assert!(!setup_matches(install_only, true));
        assert!(!setup_matches(
            &install_only.replace(", 'sh .chrono-harness/setup-maintenance.sh'", ""),
            false
        ));
        assert!(!setup_matches(
            &install_only.replace(
                "setup-check-retention.sh', 'sh .chrono-harness/setup-maintenance.sh",
                "setup-maintenance.sh', 'sh .chrono-harness/setup-check-retention.sh"
            ),
            false
        ));
        let reverse = "[tools.'http:chrono-instructions']\n[tasks.harness-setup]\nrun=['mise exec -- chrono-instructions sync-rules --host-root .','sh .chrono-harness/install-tools.sh']";
        assert!(!setup_matches(reverse, true));
        let extra = "[tools]\n[tasks.harness-setup]\nrun = ['sh .chrono-harness/install-tools.sh', 'another-command']";
        assert!(!setup_matches(extra, false));
    }
}
