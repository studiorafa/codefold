use assert_cmd::Command;
use predicates::prelude::*;

fn workspace_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap()
}

fn run_codefold(args: &[&str]) -> String {
    let assert = Command::cargo_bin("codefold")
        .unwrap()
        .current_dir(workspace_root())
        .args(args)
        .assert()
        .success();

    String::from_utf8(assert.get_output().stdout.clone()).unwrap()
}

fn run_codefold_with_env(args: &[&str], envs: &[(&str, &str)]) -> String {
    let mut command = Command::cargo_bin("codefold").unwrap();
    command
        .current_dir(workspace_root())
        .args(args)
        .env("CODEFOLD_AI_PROVIDER", "mock")
        .env_remove("CODEFOLD_AI_MOCK_RESPONSE")
        .env_remove("CODEFOLD_AI_MOCK_RESPONSES")
        .env_remove("CODEFOLD_AI_PACK_MAX_POCKETS")
        .env_remove("CODEFOLD_AI_PACK_MAX_CHARS_PER_POCKET")
        .env_remove("CODEFOLD_AI_MAX_SUMMARY_CHARS");
    for (key, value) in envs {
        command.env(key, value);
    }

    let assert = command.assert().success();
    String::from_utf8(assert.get_output().stdout.clone()).unwrap()
}

#[test]
fn folds_default_lua_fixture() {
    let output = run_codefold(&["tests/fixtures/lua_basic.lua"]);

    insta::assert_snapshot!(output, @r###"
local M = {}

function M.greet(name)
    <#1 lines=5 chars=117>
end

return M
"###);
}

#[test]
fn folds_depth_one_lua_fixture() {
    let output = run_codefold(&["tests/fixtures/lua_basic.lua", "--depth", "1"]);

    insta::assert_snapshot!(output, @r###"
local M = {}

function M.greet(name)
    local message = "hello " .. name
    if name == "admin" then
        <#1 lines=1 chars=29>
    end
    return message
end

return M
"###);
}

#[test]
fn gets_lua_pocket() {
    let output = run_codefold(&["tests/fixtures/lua_basic.lua", "--get", "1"]);

    insta::assert_snapshot!(output, @r###"
    local message = "hello " .. name
    if name == "admin" then
        return message .. "!"
    end
    return message
"###);
}

#[test]
fn expands_lua_pocket_inline() {
    let output = run_codefold(&["tests/fixtures/lua_basic.lua", "--inline", "1"]);

    insta::assert_snapshot!(output, @r###"
local M = {}

function M.greet(name)
    local message = "hello " .. name
    if name == "admin" then
        return message .. "!"
    end
    return message
end

return M
"###);
}

#[test]
fn filters_lua_starts() {
    let output = run_codefold(&["tests/fixtures/lua_basic.lua", "--starts", "function"]);

    insta::assert_snapshot!(output, @r###"
function M.greet(name)
    <#1 lines=5 chars=117>
"###);
}

#[test]
fn filters_lua_hidden_pocket_contents() {
    let output = run_codefold(&[
        "tests/fixtures/lua_basic.lua",
        "--contains",
        "return message",
    ]);

    insta::assert_snapshot!(output, @r###"
function M.greet(name)
    <#1 lines=5 chars=117>
"###);
}

#[test]
fn filters_lua_exclude_starts() {
    let output = run_codefold(&["tests/fixtures/lua_basic.lua", "--exclude-starts", "--"]);

    insta::assert_snapshot!(output, @r###"
local M = {}

function M.greet(name)
    <#1 lines=5 chars=117>
end

return M
"###);
}

#[test]
fn filters_leading_range_pocket_without_blank_line() {
    let output = run_codefold(&[
        "tests/fixtures/lua_basic.lua",
        "--range",
        "4:8",
        "--contains",
        "return message",
    ]);

    insta::assert_snapshot!(output, @r###"
    <#1 lines=5 chars=117>
"###);
}

#[test]
fn filters_reindex_visible_pockets_before_get() {
    let output = run_codefold(&[
        "tests/fixtures/python_basic.py",
        "--starts",
        "def main",
        "--get",
        "1",
    ]);

    insta::assert_snapshot!(output, @r###"
    print(greet("world"))
"###);
}

#[test]
fn ranges_preserve_whole_file_indentation_depth() {
    let output = run_codefold(&["tests/fixtures/lua_basic.lua", "--range", "4:8"]);

    insta::assert_snapshot!(output, @r###"
    <#1 lines=5 chars=117>
"###);
}

#[test]
fn renders_json_lua_fixture() {
    let output = run_codefold(&["tests/fixtures/lua_basic.lua", "--format", "json"]);
    let json: serde_json::Value = serde_json::from_str(&output).unwrap();

    insta::assert_json_snapshot!(json, @r###"
{
  "depth": 0,
  "file": "tests/fixtures/lua_basic.lua",
  "line_numbers": false,
  "pockets": [
    {
      "chars": 117,
      "hidden_line_end": 8,
      "hidden_line_start": 4,
      "id": 1,
      "indent_depth": 1,
      "line_end": 8,
      "line_start": 4,
      "lines": 5
    }
  ],
  "range": null,
  "text": "local M = {}\n\nfunction M.greet(name)\n    <#1 lines=5 chars=117>\nend\n\nreturn M",
  "warnings": []
}
"###);
}

#[test]
fn help_exposes_version_and_versioning_policy() {
    let output = run_codefold(&["--help"]);

    assert!(output.contains("Version: 0.1.0"));
    assert!(output.contains("Versioning: codefold uses SemVer"));
    assert!(output.contains("docs/VERSIONING_CONTRACT.md"));
}

#[test]
fn version_metadata_is_consistent() {
    let root = workspace_root();
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
    let changelog = std::fs::read_to_string(root.join("CHANGELOG.md")).unwrap();

    let workspace_version = manifest
        .lines()
        .find_map(|line| line.trim().strip_prefix("version = "))
        .and_then(|value| {
            value
                .trim()
                .trim_matches('"')
                .split_once('"')
                .map(|(version, _)| version)
        })
        .unwrap_or_else(|| {
            manifest
                .lines()
                .find_map(|line| line.trim().strip_prefix("version = \""))
                .and_then(|value| value.strip_suffix('"'))
                .unwrap()
        });

    assert_eq!(workspace_version, env!("CARGO_PKG_VERSION"));
    assert!(manifest.contains(&format!(
        "codefold-ai = {{ version = \"{workspace_version}\", path = \"crates/codefold-ai\" }}"
    )));
    assert!(manifest.contains(&format!(
        "codefold-core = {{ version = \"{workspace_version}\", path = \"crates/codefold-core\" }}"
    )));
    assert!(changelog.contains(&format!("## [{workspace_version}]")));
}

#[test]
fn reports_invalid_regex_cleanly() {
    Command::cargo_bin("codefold")
        .unwrap()
        .current_dir(workspace_root())
        .args(["tests/fixtures/lua_basic.lua", "--matches", "["])
        .assert()
        .failure()
        .stderr(predicate::str::contains("error: invalid regex"));
}

#[cfg(not(feature = "ai"))]
#[test]
fn ai_label_reports_feature_unavailable() {
    Command::cargo_bin("codefold")
        .unwrap()
        .current_dir(workspace_root())
        .args(["tests/fixtures/lua_basic.lua", "--ai-label"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "AI support is not included in this binary. Rebuild with --features ai or run just install-ai.",
        ));
}

#[cfg(not(feature = "ai"))]
#[test]
fn ai_command_reports_feature_unavailable() {
    Command::cargo_bin("codefold")
        .unwrap()
        .current_dir(workspace_root())
        .args(["ai", "config", "defaults"])
        .assert()
        .failure()
        .stderr(predicate::str::contains(
            "AI support is not included in this binary. Rebuild with --features ai or run just install-ai.",
        ));
}

#[test]
fn non_ai_command_ignores_invalid_ai_env() {
    let output = run_codefold_with_env(
        &["tests/fixtures/lua_basic.lua"],
        &[("CODEFOLD_AI_PACK_MAX_POCKETS", "not-a-number")],
    );

    assert!(output.contains("function M.greet(name)"));
}

#[cfg(feature = "ai")]
#[test]
fn ai_config_defaults_prints_toml() {
    let output = run_codefold_with_env(&["ai", "config", "defaults"], &[]);

    assert!(output.contains("[ai]"));
    assert!(output.contains("[ai.pack.budget]"));
    assert!(output.contains("gemini-2.5-flash-lite"));
}

#[cfg(feature = "ai")]
#[test]
fn ai_config_file_controls_pack_budget() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("config.toml");
    std::fs::write(
        &path,
        r#"
[ai]
provider = "mock"

[ai.pack.budget]
max_chars_per_pocket = 5
max_total_chars = 100
max_pockets = 1
"#,
    )
    .unwrap();
    let output = run_codefold_with_env(
        &[
            "--config",
            path.to_str().unwrap(),
            "tests/fixtures/lua_basic.lua",
            "--ai-label",
        ],
        &[(
            "CODEFOLD_AI_MOCK_RESPONSE",
            r#"{"labels":[{"id":1,"summary":"Builds greeting output."}]}"#,
        )],
    );

    assert!(output.contains("warning: AI packed pocket #1 was truncated to 5 chars."));
}

#[cfg(feature = "ai")]
#[test]
fn ai_label_renders_mock_summary() {
    let output = run_codefold_with_env(
        &["tests/fixtures/lua_basic.lua", "--ai-label"],
        &[(
            "CODEFOLD_AI_MOCK_RESPONSE",
            r#"{"labels":[{"id":1,"summary":"Builds greeting text and handles admin punctuation. Open for greeting behavior changes."}]}"#,
        )],
    );

    assert!(output.contains("<ai: Builds greeting text"));
    assert!(!output.contains("AIza"));
}

#[cfg(feature = "ai")]
#[test]
fn ai_ask_renders_route_and_safe_command() {
    let output = run_codefold_with_env(
        &[
            "tests/fixtures/lua_basic.lua",
            "--ask",
            "where is greeting built?",
        ],
        &[(
            "CODEFOLD_AI_MOCK_RESPONSE",
            r#"{"relevant_pockets":[1],"confidence":"high","reason":"Pocket #1 contains the hidden greeting body.","suggested_commands":["ignored"]}"#,
        )],
    );

    assert!(output.contains("AI route:"));
    assert!(output.contains("confidence: high"));
    assert!(output.contains("codefold tests/fixtures/lua_basic.lua --get 1"));
}

#[cfg(feature = "ai")]
#[test]
fn ai_label_and_ask_use_sequenced_mock_responses() {
    let responses = concat!(
        r#"{"labels":[{"id":1,"summary":"Builds greeting output. Open for greeting changes."}]}"#,
        "\n---CODEFOLD-AI---\n",
        r#"{"relevant_pockets":[1],"confidence":"medium","reason":"The label points to greeting output.","suggested_commands":[]}"#
    );
    let output = run_codefold_with_env(
        &[
            "tests/fixtures/lua_basic.lua",
            "--ai-label",
            "--ask",
            "where is greeting built?",
        ],
        &[("CODEFOLD_AI_MOCK_RESPONSES", responses)],
    );

    assert!(output.contains("AI route:"));
    assert!(output.contains("<ai: Builds greeting output."));
}

#[cfg(feature = "ai")]
#[test]
fn ai_json_contains_structured_ai_without_key() {
    let output = run_codefold_with_env(
        &[
            "tests/fixtures/lua_basic.lua",
            "--ai-label",
            "--format",
            "json",
        ],
        &[(
            "CODEFOLD_AI_MOCK_RESPONSE",
            r#"{"labels":[{"id":1,"summary":"Builds greeting output."}]}"#,
        )],
    );
    let json: serde_json::Value = serde_json::from_str(&output).unwrap();

    assert_eq!(json["ai"]["provider"], "mock");
    assert_eq!(json["ai"]["key_source"], "mock");
    assert_eq!(json["ai"]["labels"][0]["id"], 1);
    assert!(!output.contains("secret"));
}

#[cfg(feature = "ai")]
#[test]
fn ai_malformed_response_falls_back_to_folded_view() {
    let output = run_codefold_with_env(
        &["tests/fixtures/lua_basic.lua", "--ai-label"],
        &[("CODEFOLD_AI_MOCK_RESPONSE", "not json")],
    );

    assert!(output.contains("warning: AI response could not be parsed."));
    assert!(output.contains("<#1 lines=5 chars=117>"));
}
